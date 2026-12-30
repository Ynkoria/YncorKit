mod facts;
mod host;
mod launch;
mod lists;
mod menu;
mod music;
pub mod parts;
mod pictures;
pub mod pieces;
mod pins;
mod playback;
mod state;
mod view;
mod watching;

pub use pictures::drawable;
pub use state::Bar;

use super::link::{Wish, Word, read, write};
use async_channel::{Receiver, Sender};
use gpui::*;
use host::Host;
use std::io::{stdin, stdout};
use std::thread;
use yncorkit_platform::{bar, journal};

pub fn run() {
    journal::note_crashes();
    let words = listen();
    let wishes = speak();
    let app = gpui_platform::application().with_quit_mode(QuitMode::Explicit);
    app.run(|cx| {
        cx.spawn(async move |cx| {
            let mut host = Host::new(wishes);
            while let Ok(word) = words.recv().await {
                host.take(word, cx).await;
            }
            host.close(cx);
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
}

fn listen() -> Receiver<Word> {
    let (sender, words) = async_channel::unbounded();
    thread::spawn(move || {
        read(stdin().lock(), |word| {
            let _ = sender.try_send(word);
        });
    });
    words
}

fn speak() -> Sender<Wish> {
    let (sender, wishes) = async_channel::unbounded::<Wish>();
    thread::spawn(move || {
        let mut output = stdout().lock();
        while let Ok(wish) = wishes.recv_blocking() {
            bar::allow_front();
            if !write(&mut output, &wish) {
                break;
            }
        }
    });
    sender
}
