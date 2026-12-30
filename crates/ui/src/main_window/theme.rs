use crate::color_chooser::{Chosen, ColorChooser};
use crate::style::*;
use crate::text_box::{Changed, TextBox};
use gpui::*;
use std::time::Duration;
use super::{Dialog, MainWindow, Page};
use yncorkit_colors::Color;

const COPIED_TIME: Duration = Duration::from_millis(1200);

#[derive(Clone, Copy, PartialEq)]
pub enum Tint {
    Accent,
    Glow,
}

pub struct ThemeEditor {
    pub draft: Theme,
    pub fonts: Option<Vec<&'static str>>,
    pub copied: Option<&'static str>,
    _copied: Option<Task<()>>,
    pub shows_chooser: bool,
    pub accent: Entity<ColorChooser>,
    pub custom: Entity<ColorChooser>,
    pub custom_text: Entity<TextBox>,
    _subscriptions: [Subscription; 3],
}

impl ThemeEditor {
    pub fn new(saved: &Theme, hint: SharedString, cx: &mut Context<MainWindow>) -> Self {
        let color = Color::from(saved.accent);
        let accent = cx.new(|_| ColorChooser::new(color, 46., 6.));
        let custom = cx.new(|_| ColorChooser::new(color, 170., 18.));
        let custom_text = cx.new(|cx| TextBox::writing(hint, cx));
        let _subscriptions = [
            cx.subscribe(&accent, |this, _, chosen: &Chosen, cx| {
                let color = chosen.0.number();
                this.change_theme(|theme| theme.accent = color, cx);
            }),
            cx.subscribe(&custom, |this, _, chosen: &Chosen, cx| {
                let text = chosen.0.hex();
                this.theme.custom_text.update(cx, |input, cx| input.set_text(&text, cx));
            }),
            cx.subscribe(&custom_text, |this, input, _: &Changed, cx| {
                if let Some(color) = Color::parse(input.read(cx).text()) {
                    this.theme.custom.update(cx, |chooser, cx| chooser.show(color, cx));
                }
            }),
        ];
        Self {
            draft: saved.clone(),
            fonts: None,
            copied: None,
            _copied: None,
            shows_chooser: true,
            accent,
            custom,
            custom_text,
            _subscriptions,
        }
    }
}

impl MainWindow {
    pub fn change_theme(&mut self, change: impl FnOnce(&mut Theme), cx: &mut Context<Self>) {
        change(&mut self.theme.draft);
        self.wheel.just_saved = false;
        self.show_theme(cx);
    }

    pub fn change_saved_theme(&mut self, change: &dyn Fn(&mut Theme), cx: &mut Context<Self>) {
        change(&mut self.settings.theme);
        self.save_settings(cx);
        self.change_theme(change, cx);
    }

    fn show_theme(&self, cx: &mut Context<Self>) {
        use_theme(&self.theme.draft);
        let accent = Color::from(self.theme.draft.accent);
        self.theme.accent.update(cx, |chooser, cx| chooser.show(accent, cx));
        cx.refresh_windows();
    }

    pub fn leave_theme(&mut self, next: Page, cx: &mut Context<Self>) {
        self.theme.fonts = None;
        let is_edited = self.theme.draft != self.settings.theme;
        if is_edited && !matches!(next, Page::Wheel | Page::Theme) {
            self.theme.draft = self.settings.theme.clone();
            self.show_theme(cx);
        }
    }

    pub fn save_theme(&mut self, cx: &mut Context<Self>) {
        self.stop_recording(cx);
        self.settings.theme = self.theme.draft.clone();
        self.settings.wheel.mouse = self.wheel.draft.mouse.clone();
        self.settings.wheel.keyboard = self.wheel.draft.keyboard.clone();
        self.save_settings(cx);
        self.apply_wheel(cx);
        self.show_saved(cx);
    }

    pub fn reset_theme(&mut self, cx: &mut Context<Self>) {
        let custom = self.theme.draft.custom.clone();
        self.change_theme(|theme| *theme = Theme { custom, ..Theme::default() }, cx);
    }

    pub fn toggle_fonts(&mut self, cx: &mut Context<Self>) {
        self.theme.fonts = if self.theme.fonts.is_some() {
            None
        } else {
            let installed = cx.text_system().all_font_names();
            Some(FONTS.into_iter().filter(|font| installed.iter().any(|name| name == font)).collect())
        };
        cx.notify();
    }

    pub fn copy_color(&mut self, name: &'static str, text: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.theme.copied = Some(name);
        self.theme._copied = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COPIED_TIME).await;
            let _ = this.update(cx, |this, cx| {
                this.theme.copied = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub fn open_custom_color(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let color = Color::from(self.theme.draft.accent);
        self.theme.custom.update(cx, |chooser, cx| chooser.show(color, cx));
        self.theme.custom_text.update(cx, |input, cx| input.set_text(&color.hex(), cx));
        self.open_dialog(Dialog::CustomColor, window, cx);
    }

    pub fn custom_color(&self) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(self.theme.custom.clone())
            .child(self.theme.custom_text.clone())
    }

    pub fn custom_color_buttons(&self, cx: &mut Context<Self>) -> Div {
        let choices = [(Tint::Glow, "use_as_glow"), (Tint::Accent, "use_as_accent")];
        div().flex().gap_2().children(choices.map(|(tint, name)| {
            let kind = if tint == Tint::Accent { ButtonKind::Primary } else { ButtonKind::Plain };
            button(name, kind, None, self.text(&format!("theme.{name}"))).on_click(cx.listener(
                move |this, _, _, cx| {
                    let color = this.theme.custom.read(cx).color().number();
                    this.close_dialog(cx);
                    this.change_theme(
                        |theme| {
                            theme.add_custom(color);
                            match tint {
                                Tint::Accent => theme.accent = color,
                                Tint::Glow => theme.glow = color,
                            }
                        },
                        cx,
                    );
                },
            ))
        }))
    }
}
