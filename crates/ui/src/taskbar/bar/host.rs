use super::Bar;
use crate::style::use_theme;
use crate::taskbar::decor::Decor;
use crate::taskbar::link::{Look, Wish, Word, Work};
use async_channel::Sender;
use gpui::*;
use yncorkit_platform::{bar, journal, overlay};

pub struct Host {
    wishes: Sender<Wish>,
    work: Work,
    bar: Option<WindowHandle<Bar>>,
    decor: Option<Entity<Decor>>,
}

impl Host {
    pub fn new(wishes: Sender<Wish>) -> Self {
        Self { wishes, work: Work::default(), bar: None, decor: None }
    }

    pub async fn take(&mut self, word: Word, cx: &mut AsyncApp) {
        match word {
            Word::Work(work) => {
                self.work = work;
                self.tell(word, cx);
            }
            Word::Look(look) => {
                use_theme(&look.theme);
                self.show_decor(&look, cx);
                self.show_bar(look, cx).await;
            }
        }
    }

    pub fn close(&mut self, cx: &mut AsyncApp) {
        self.close_decor(cx);
        self.close_bar(cx);
    }

    fn tell(&self, word: Word, cx: &mut AsyncApp) {
        if let Some(bar) = self.bar {
            let _ = bar.update(cx, |bar, window, cx| bar.take_word(word, window, cx));
        }
    }

    async fn show_bar(&mut self, look: Box<Look>, cx: &mut AsyncApp) {
        if !look.settings.enabled {
            return self.close_bar(cx);
        }
        if self.bar.is_some() {
            return self.tell(Word::Look(look), cx);
        }
        self.bar = open(*look, self.wishes.clone(), cx).await;
        self.tell(Word::Work(self.work), cx);
    }

    fn show_decor(&mut self, look: &Look, cx: &mut AsyncApp) {
        if !look.settings.corners.enabled && !look.settings.frame.enabled {
            return self.close_decor(cx);
        }
        let look = look.clone();
        match &self.decor {
            Some(decor) => decor.update(cx, |decor, cx| decor.show(look, cx)),
            None => self.decor = Some(cx.new(|cx| Decor::new(look, cx))),
        }
    }

    fn close_bar(&mut self, cx: &mut AsyncApp) {
        if let Some(bar) = self.bar.take() {
            drop(bar.update(cx, |bar, _, cx| bar.rest(cx)).ok().flatten());
            let _ = bar.update(cx, |_, window, _| window.remove_window());
        }
    }

    fn close_decor(&mut self, cx: &mut AsyncApp) {
        if let Some(decor) = self.decor.take() {
            drop(decor.update(cx, |decor, cx| decor.close(cx)));
        }
    }
}

async fn open(look: Look, wishes: Sender<Wish>, cx: &mut AsyncApp) -> Option<WindowHandle<Bar>> {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), size(px(300.), px(100.))))),
        titlebar: None,
        focus: false,
        show: false,
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        ..WindowOptions::default()
    };
    let window = cx.update(|cx| {
        cx.open_window(options, |window, cx| cx.new(|cx| Bar::new(look, wishes, window, cx)))
    });
    let Ok(window) = window.await else {
        journal::note(format_args!("Could not open the taskbar"));
        return None;
    };
    let native = window.update(cx, |bar, _, _| bar.native).unwrap_or_default();
    if native == 0 {
        return None;
    }
    overlay::prepare(native);
    bar::never_takes_focus(native);
    let _ = window.update(cx, |bar, _, cx| bar.start(cx));
    Some(window)
}
