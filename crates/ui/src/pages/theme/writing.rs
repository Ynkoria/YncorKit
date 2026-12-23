use crate::main_window::MainWindow;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::tints::field;

impl MainWindow {
    pub fn writing_row(&self, cx: &mut Context<Self>) -> Div {
        let sizes = [
            ("small", TextSize::Small),
            ("medium", TextSize::Medium),
            ("large", TextSize::Large),
        ];
        let used = self.theme.draft.text_size;
        let sizes = segments().children(sizes.map(|(name, size)| {
            let text = self.text(&format!("theme.{name}"));
            segment(name, None, text, size == used, highlight_color()).on_click(cx.listener(
                move |this, _, _, cx| this.change_theme(|theme| theme.text_size = size, cx),
            ))
        }));
        div()
            .flex()
            .flex_1()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(muted(13.5).whitespace_nowrap().child(self.text("theme.font")))
                    .child(self.font_picker(cx)),
            )
            .child(sizes.w(px(161.)))
            .child(self.motions(&[Motion::Fast, Motion::Smooth, Motion::Off], false, cx).w(px(176.)))
    }

    pub fn motions(&self, shown: &[Motion], with_icons: bool, cx: &mut Context<Self>) -> Div {
        let used = self.theme.draft.motion;
        segments().children(shown.iter().map(|motion| {
            let motion = *motion;
            let (name, icon) = match motion {
                Motion::Fast => ("fast", icon!("fast")),
                Motion::Smooth => ("smooth", icon!("curve")),
                Motion::Off => ("off", icon!("close")),
            };
            let text = self.text(&format!("theme.{name}"));
            segment(name, with_icons.then_some(icon), text, motion == used, highlight_color())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.change_theme(|theme| theme.motion = motion, cx);
                }))
        }))
    }

    fn font_picker(&self, cx: &mut Context<Self>) -> Div {
        let list = self.theme.fonts.as_ref().map(|fonts| {
            let rows = fonts.iter().enumerate().map(|(index, name)| {
                let name = *name;
                let is_used = self.theme.draft.font == name;
                div()
                    .id(("font", index))
                    .role(Role::Button)
                    .aria_label(shown_name(name))
                    .tab_index(0)
                    .px(px(10.))
                    .py(px(4.))
                    .rounded(corner_size(5.))
                    .font_family(name)
                    .text_size(font_size(13.5))
                    .cursor_pointer()
                    .hover(|style| style.bg(shade(0x1c)))
                    .focus_visible(|style| style.bg(shade(0x1c)))
                    .when(is_used, |row| row.text_color(rgb(highlight_color())))
                    .child(shown_name(name))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.theme.fonts = None;
                        this.change_theme(|theme| theme.font = name.to_owned(), cx);
                    }))
            });
            let rows: Vec<_> = rows.collect();
            let list = div()
                .id("fonts")
                .absolute()
                .bottom(px(33.))
                .left_0()
                .w(px(190.))
                .p(px(5.))
                .occlude()
                .rounded(corner_size(8.))
                .border_1()
                .border_color(rgb(tone(0x5a5b61)))
                .bg(rgb(tone(0x2d2e33)))
                .shadow_lg()
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.theme.fonts = None;
                    cx.notify();
                }))
                .children(rows);
            deferred(list)
        });
        let is_open = list.is_some();
        let used = shown_name(&self.theme.draft.font);
        let picker = field("font", None, used)
            .w(px(174.))
            .justify_between()
            .child(icon!("down").flex_shrink_0().size(px(11.)).text_color(rgb(muted_color())))
            .when(!is_open, |picker| {
                picker.on_click(cx.listener(|this, _, _, cx| this.toggle_fonts(cx)))
            });
        div().relative().child(picker).children(list)
    }
}

fn shown_name(font: &str) -> SharedString {
    font.trim_end_matches(" Text").to_owned().into()
}
