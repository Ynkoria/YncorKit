use super::{Crash, backup};
use crate::language::Translation;
use crate::settings::Settings;
use std::env;
use std::io::{Write, stdin};
use std::process::{Child, ChildStdin, Command, Stdio, id};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread;
use yncorkit_platform::guard::{End, LEAVES, NO_ANSWER, RETURNS, RETURNS_SAFELY, watch};
use yncorkit_platform::{bar, journal, question};

pub const ARGUMENT: &str = "--guard";
pub const AGAIN: &str = "--again";
pub const SAFE: &str = "--safe";
const MOST_STARTS: usize = 2;

static WORDS: Mutex<Option<ChildStdin>> = Mutex::new(None);
static IS_LEAVING: AtomicBool = AtomicBool::new(false);

pub fn start() {
    thread::spawn(|| {
        for _ in 0..MOST_STARTS {
            let mut words = WORDS.lock().unwrap_or_else(PoisonError::into_inner);
            if IS_LEAVING.load(Ordering::Acquire) {
                return;
            }
            let Some(mut child) = open() else {
                return;
            };
            *words = child.stdin.take();
            drop(words);
            let _ = child.wait();
            if IS_LEAVING.load(Ordering::Acquire) {
                return;
            }
            journal::note(format_args!("The guard was closed"));
        }
    });
}

fn open() -> Option<Child> {
    Command::new(env::current_exe().ok()?)
        .args([ARGUMENT, &id().to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .inspect_err(|error| journal::note(format_args!("Could not start the guard: {error}")))
        .ok()
}

pub fn leave() {
    say(LEAVES);
}

pub fn return_after_leaving(is_safe: bool) -> bool {
    say(if is_safe { RETURNS_SAFELY } else { RETURNS })
}

fn say(word: u8) -> bool {
    IS_LEAVING.store(true, Ordering::Release);
    let mut words = WORDS.lock().unwrap_or_else(PoisonError::into_inner);
    words.as_mut().is_some_and(|words| words.write_all(&[word]).and_then(|()| words.flush()).is_ok())
}

pub fn run(process: Option<String>) {
    let Some(process) = process.and_then(|text| text.parse().ok()) else {
        return;
    };
    let end = watch(process, stdin());
    bar::hide_windows_bar(false);
    match end {
        End::Left => {}
        End::Returns => reopen(AGAIN),
        End::ReturnsSafely => reopen(SAFE),
        End::Stopped => bar::sweep(),
        End::Crashed(code) => {
            bar::sweep();
            crashed(code);
        }
    }
}

fn crashed(code: u32) {
    let last = Crash::last();
    let crash = Crash::new(code, journal::take_crash().unwrap_or_default());
    if crash.place.is_empty() {
        journal::note(format_args!("Closed unexpectedly with 0x{code:08X}"));
    }
    crash.keep();
    if code == NO_ANSWER {
        return;
    }
    if !last.is_some_and(|last| crash.is_soon_after(&last)) {
        return reopen(AGAIN);
    }
    let translation = Translation::choose(Settings::load().settings.language.as_deref());
    let steady = backup::steady();
    let name = if steady.is_some() { "crash.again_backup" } else { "crash.again" };
    let reason = translation.get(crash.reason());
    let text = translation.get(name).replace("{reason}", &reason).replace("\\n", "\n");
    if question::ask(&translation.get("app.name"), &text) {
        if let Some(steady) = steady {
            backup::put_back(&steady);
        }
        reopen(AGAIN);
    }
}

fn reopen(how: &str) {
    let opened = env::current_exe().and_then(|program| Command::new(program).arg(how).spawn());
    if let Err(error) = opened {
        journal::note(format_args!("Could not open YncorKit again: {error}"));
    }
}
