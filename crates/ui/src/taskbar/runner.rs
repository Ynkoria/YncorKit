use super::link::{ARGUMENT, Look, Wish, Word, Work, read, write};
use super::IS_OFFERED;
use super::wishes::fulfil;
use crate::safety::Crash;
use crate::wheel::update_main;
use async_channel::Sender;
use gpui::*;
use std::env;
use std::io::BufReader;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};
use yncorkit_platform::{bar, journal};

const PATIENCE: Duration = Duration::from_secs(4);
const PAUSE: Duration = Duration::from_millis(50);
const AGAIN: Duration = Duration::from_millis(600);
const TROUBLE: Duration = Duration::from_secs(5 * 60);
const MOST_CRASHES: usize = 2;

type Shared = Arc<Mutex<Child>>;

#[derive(Default)]
struct Runner {
    run: Option<Run>,
    look: Option<Look>,
    turn: usize,
    crashes: Vec<Instant>,
    hides_windows: Option<bool>,
}

struct Run {
    words: Sender<Word>,
    child: Shared,
    turn: usize,
    _wishes: Task<()>,
}

impl Global for Runner {}

pub fn apply(look: Option<Look>, cx: &mut App) {
    let look = look.filter(|_| IS_OFFERED);
    hide_windows_bar(look.as_ref().is_some_and(|look| look.settings.enabled && look.settings.hides_windows), cx);
    let runner = cx.default_global::<Runner>();
    if runner.look == look {
        return;
    }
    runner.look = look;
    match (&runner.look, &runner.run) {
        (Some(look), Some(run)) => {
            let _ = run.words.try_send(Word::Look(Box::new(look.clone())));
        }
        (Some(_), None) => {
            runner.crashes.clear();
            start(cx);
        }
        (None, Some(_)) => stop(cx),
        (None, None) => {}
    }
}

fn hide_windows_bar(is_wanted: bool, cx: &mut App) {
    if cx.default_global::<Runner>().hides_windows.replace(is_wanted) == Some(is_wanted) {
        return;
    }
    let job = cx.background_spawn(async move { bar::hide_windows_bar(is_wanted) });
    cx.spawn(async move |cx| {
        if !job.await && is_wanted {
            cx.update(|cx| update_main(cx, |main, cx| main.windows_bar_stays(cx)));
        }
    })
    .detach();
}

pub fn tell(work: Work, cx: &App) {
    if let Some(run) = cx.try_global::<Runner>().and_then(|runner| runner.run.as_ref()) {
        let _ = run.words.try_send(Word::Work(work));
    }
}

pub fn is_running(cx: &App) -> bool {
    cx.try_global::<Runner>().is_some_and(|runner| runner.run.is_some())
}

fn start(cx: &mut App) {
    let Some(look) = cx.global::<Runner>().look.clone() else {
        return;
    };
    let Some((child, words, wishes)) = open() else {
        return give_up(cx);
    };
    let _ = words.try_send(Word::Look(Box::new(look)));
    let runner = cx.global_mut::<Runner>();
    runner.turn += 1;
    let turn = runner.turn;
    let _wishes = cx.spawn(async move |cx| {
        while let Ok(wish) = wishes.recv().await {
            cx.update(|cx| fulfil(wish, cx));
        }
        cx.background_spawn(async { bar::sweep() }).await;
        cx.background_executor().timer(AGAIN).await;
        cx.update(|cx| ended(turn, cx));
    });
    cx.global_mut::<Runner>().run = Some(Run { words, child, turn, _wishes });
}

fn open() -> Option<(Shared, Sender<Word>, async_channel::Receiver<Wish>)> {
    let program = env::current_exe().ok()?;
    let mut child = Command::new(program)
        .arg(ARGUMENT)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .inspect_err(|error| journal::note(format_args!("Could not start the taskbar: {error}")))
        .ok()?;
    let (mut input, output) = (child.stdin.take()?, child.stdout.take()?);
    let (words, spoken) = async_channel::unbounded::<Word>();
    let (sender, wishes) = async_channel::unbounded();
    thread::spawn(move || {
        while let Ok(word) = spoken.recv_blocking() {
            if !write(&mut input, &word) {
                break;
            }
        }
    });
    thread::spawn(move || {
        read(BufReader::new(output), |wish| {
            let _ = sender.try_send(wish);
        });
    });
    Some((Arc::new(Mutex::new(child)), words, wishes))
}

fn stop(cx: &mut App) {
    let Some(Run { words, child, .. }) = cx.global_mut::<Runner>().run.take() else {
        return;
    };
    drop(words);
    cx.background_spawn(async move {
        end(&child);
        bar::sweep();
    })
    .detach();
}

fn end(child: &Shared) {
    let mut child = child.lock().unwrap_or_else(PoisonError::into_inner);
    let started = Instant::now();
    while started.elapsed() < PATIENCE {
        if !matches!(child.try_wait(), Ok(None)) {
            return;
        }
        thread::sleep(PAUSE);
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn keep_crash(child: &Shared) {
    let mut child = child.lock().unwrap_or_else(PoisonError::into_inner);
    if let Ok(Some(status)) = child.try_wait()
        && let Some(code) = status.code().filter(|code| *code != 0)
    {
        Crash::of_bar(code.cast_unsigned()).keep();
    }
}

fn ended(turn: usize, cx: &mut App) {
    let runner = cx.global_mut::<Runner>();
    if runner.run.as_ref().is_none_or(|run| run.turn != turn) {
        return;
    }
    if let Some(run) = runner.run.take() {
        cx.background_spawn(async move {
            end(&run.child);
            keep_crash(&run.child);
        })
        .detach();
    }
    let runner = cx.global_mut::<Runner>();
    runner.crashes.retain(|crash| crash.elapsed() < TROUBLE);
    runner.crashes.push(Instant::now());
    if runner.crashes.len() >= MOST_CRASHES {
        give_up(cx);
    } else {
        start(cx);
    }
}

fn give_up(cx: &mut App) {
    journal::note(format_args!("The taskbar stopped working and stays closed"));
    cx.global_mut::<Runner>().look = None;
    cx.defer(|cx| update_main(cx, |main, cx| main.taskbar_failed(cx)));
}
