use crate::{Result, time};
use std::time::{Duration, Instant, SystemTime};
use std::{env, thread};
use windows::Win32::Graphics::Printing::{
    ClosePrinter, EnumJobsW, EnumPrintersW, JOB_CONTROL_DELETE, JOB_INFO_1W, OpenPrinterW, PRINTER_ENUM_CONNECTIONS,
    PRINTER_ENUM_LOCAL, PRINTER_HANDLE, PRINTER_INFO_4W, SetJobW,
};
use windows::core::PCWSTR;

const MAX_JOBS: u32 = 256;
const STUCK_AFTER: Duration = Duration::from_secs(10 * 60);
const CANCEL_LIMIT: Duration = Duration::from_secs(5);

struct Printer(PRINTER_HANDLE);

impl Drop for Printer {
    fn drop(&mut self) {
        let _ = unsafe { ClosePrinter(self.0) };
    }
}

struct List {
    buffer: Vec<u64>,
    count: usize,
}

impl List {
    fn read(call: impl Fn(Option<&mut [u8]>, &mut u32, &mut u32) -> Result<()>) -> Result<Self> {
        let (mut needed, mut count) = (0, 0);
        let first = call(None, &mut needed, &mut count);
        if needed == 0 {
            return first.map(|()| Self {
                buffer: Vec::new(),
                count: 0,
            });
        }
        let mut buffer = vec![0u64; (needed as usize).div_ceil(size_of::<u64>())];
        let bytes = unsafe {
            std::slice::from_raw_parts_mut(buffer.as_mut_ptr().cast(), needed as usize)
        };
        call(Some(bytes), &mut needed, &mut count)?;
        Ok(Self {
            buffer,
            count: count as usize,
        })
    }

    fn rows<T>(&self) -> &[T] {
        if self.count == 0 {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(self.buffer.as_ptr().cast(), self.count) }
    }
}

struct Job {
    printer: usize,
    id: u32,
}

pub fn stuck_jobs() -> Result<usize> {
    Ok(find_stuck()?.1.len())
}

pub fn cancel_stuck_jobs() -> Result<usize> {
    let (printers, jobs) = find_stuck()?;
    for job in &jobs {
        let printer = &printers[job.printer];
        unsafe { SetJobW(printer.0, job.id, 0, None, JOB_CONTROL_DELETE) }.ok()?;
    }
    let start = Instant::now();
    while stuck_jobs()? > 0 && start.elapsed() < CANCEL_LIMIT {
        thread::sleep(Duration::from_millis(200));
    }
    Ok(jobs.len())
}

fn find_stuck() -> Result<(Vec<Printer>, Vec<Job>)> {
    let kinds = PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS;
    let list = List::read(|buffer, needed, count| unsafe {
        EnumPrintersW(kinds, None, 4, buffer, needed, count)
    })?;
    let user = env::var("USERNAME").unwrap_or_default();
    let (mut printers, mut jobs) = (Vec::new(), Vec::new());
    for row in list.rows::<PRINTER_INFO_4W>() {
        let mut handle = PRINTER_HANDLE::default();
        if unsafe { OpenPrinterW(PCWSTR(row.pPrinterName.0), &mut handle, None) }.is_err() {
            continue;
        }
        let printer = Printer(handle);
        if let Ok(ids) = stuck_in(&printer, &user) {
            jobs.extend(ids.into_iter().map(|id| Job { printer: printers.len(), id }));
        }
        printers.push(printer);
    }
    Ok((printers, jobs))
}

fn stuck_in(printer: &Printer, user: &str) -> Result<Vec<u32>> {
    let now = SystemTime::now();
    let jobs = List::read(|buffer, needed, count| unsafe {
        EnumJobsW(printer.0, 0, MAX_JOBS, 1, buffer, needed, count)
    })?;
    let is_stuck = |job: &&JOB_INFO_1W| {
        let is_own = !job.pUserName.is_null()
            && unsafe { job.pUserName.to_string() }.is_ok_and(|name| name.eq_ignore_ascii_case(user));
        let sent = time::from_systemtime(&job.Submitted);
        is_own && sent.is_some_and(|sent| now.duration_since(sent).is_ok_and(|age| age > STUCK_AFTER))
    };
    Ok(jobs.rows::<JOB_INFO_1W>().iter().filter(is_stuck).map(|job| job.JobId).collect())
}
