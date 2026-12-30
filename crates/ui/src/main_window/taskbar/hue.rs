use crate::main_window::MainWindow;
use crate::taskbar::settings::BarSettings;
use gpui::*;
use yncorkit_colors::Color;

#[derive(Clone, Copy, PartialEq)]
pub enum Hue {
    First,
    Second,
    Ink,
    Light,
    MusicFirst,
    MusicSecond,
    MusicThird,
    CornerFirst,
    CornerSecond,
    CornerThird,
    FrameFirst,
    FrameSecond,
    FrameThird,
}

impl Hue {
    pub fn of(self, bar: &BarSettings) -> u32 {
        let (color, music) = (&bar.style.color, &bar.style.music);
        let (corners, frame) = (&bar.corners.music.own, &bar.frame.music.own);
        match self {
            Self::First => color.first,
            Self::Second => color.second,
            Self::Ink => color.own_ink,
            Self::Light => color.light.unwrap_or_else(crate::style::highlight_color),
            Self::MusicFirst => music.own[0],
            Self::MusicSecond => music.own[1],
            Self::MusicThird => music.own[2],
            Self::CornerFirst => corners[0],
            Self::CornerSecond => corners[1],
            Self::CornerThird => corners[2],
            Self::FrameFirst => frame[0],
            Self::FrameSecond => frame[1],
            Self::FrameThird => frame[2],
        }
    }

    pub fn change(self, bar: &mut BarSettings, wanted: u32) {
        let (color, own) = (&mut bar.style.color, &mut bar.style.music.own);
        let (corners, frame) = (&mut bar.corners.music.own, &mut bar.frame.music.own);
        match self {
            Self::First => color.first = wanted,
            Self::Second => color.second = wanted,
            Self::Ink => color.own_ink = wanted,
            Self::Light => color.light = Some(wanted),
            Self::MusicFirst => own[0] = wanted,
            Self::MusicSecond => own[1] = wanted,
            Self::MusicThird => own[2] = wanted,
            Self::CornerFirst => corners[0] = wanted,
            Self::CornerSecond => corners[1] = wanted,
            Self::CornerThird => corners[2] = wanted,
            Self::FrameFirst => frame[0] = wanted,
            Self::FrameSecond => frame[1] = wanted,
            Self::FrameThird => frame[2] = wanted,
        }
    }
}

impl MainWindow {
    pub fn pick_hue(&mut self, hue: Hue, cx: &mut Context<Self>) {
        self.bar.picked = if self.bar.picked == Some(hue) { None } else { Some(hue) };
        self.show_picked(cx);
        cx.notify();
    }

    pub(super) fn show_picked(&self, cx: &mut Context<Self>) {
        let Some(hue) = self.bar.picked else {
            return;
        };
        let color = Color::from(hue.of(&self.settings.taskbar));
        self.bar.chooser.update(cx, |chooser, cx| chooser.show(color, cx));
        self.bar.color_text.update(cx, |input, cx| input.set_text(&color.hex(), cx));
    }

    pub fn choose_hue(&mut self, hue: Hue, color: u32, cx: &mut Context<Self>) {
        self.change_bar(|bar| hue.change(bar, color), cx);
        self.show_picked(cx);
    }

    pub(super) fn color_chosen(&mut self, color: Color, writes: bool, cx: &mut Context<Self>) {
        let Some(hue) = self.bar.picked else {
            return;
        };
        self.change_bar(|bar| hue.change(bar, color.number()), cx);
        if writes {
            self.bar.color_text.update(cx, |input, cx| input.set_text(&color.hex(), cx));
        } else {
            self.bar.chooser.update(cx, |chooser, cx| chooser.show(color, cx));
        }
    }

    pub fn finish_hue(&mut self, cx: &mut Context<Self>) {
        if let Some(hue) = self.bar.picked.take() {
            let color = hue.of(&self.settings.taskbar);
            self.settings.taskbar.remember_color(color);
            self.save_settings(cx);
        }
        cx.notify();
    }
}
