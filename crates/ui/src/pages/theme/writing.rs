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
            sliding_segment("text_sizes", name, None, text, size == used, highlight_color()).on_click(cx.listener(
                move |this, _, _, cx| this.change_theme(|theme| theme.text_size = size, cx),
            ))
        }));
        div()
            .flex()
            .flex_1()
            .items_center()
            .min_w_0()
            .justify_between()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap(px(4.))
                    .child(muted(13.5).whitespace_nowrap().child(self.text("theme.font")))
                    .child(self.font_picker(cx)),
            )
            .child(sizes.w(px(161.)).flex_shrink_0())
            .child(self.motions(cx).w(px(176.)).flex_shrink_0())
    }

    fn motions(&self, cx: &mut Context<Self>) -> Div {
        self.motion_speeds("app_motion", self.theme.draft.motion, cx, |this, motion, cx| {
            this.page_turn += 1;
            this.change_theme(|theme| theme.motion = motion, cx);
        })
    }

    pub fn motion_speeds(
        &self,
        group: &'static str,
        used: Motion,
        cx: &mut Context<Self>,
        choose: fn(&mut Self, Motion, &mut Context<Self>),
    ) -> Div {
        let speeds = [("fast", Motion::Fast), ("smooth", Motion::Smooth), ("off", Motion::Off)];
        segments().children(speeds.map(|(name, motion)| {
            let text = self.text(&format!("theme.{name}"));
            sliding_segment(group, name, None, text, motion == used, highlight_color())
                .on_click(cx.listener(move |this, _, _, cx| choose(this, motion, cx)))
        }))
    }

    pub fn page_motion_row(&self, cx: &mut Context<Self>) -> Div {
        let used = self.theme.draft.page_motion;
        let kinds = PageMotion::ALL.map(|kind| {
            let text = self.text(&format!("theme.page.{}", kind.name()));
            sliding_segment("page_motions", kind.name(), None, text, kind == used, highlight_color())
                .on_click(cx.listener(move |this, _, _, cx| this.choose_page_motion(kind, cx)))
        });
        div()
            .flex()
            .flex_1()
            .items_center()
            .gap(px(12.))
            .child(muted(13.5).whitespace_nowrap().child(self.text("theme.page_motion")))
            .child(segments().flex_1().min_w_0().children(kinds))
    }

    fn choose_page_motion(&mut self, kind: PageMotion, cx: &mut Context<Self>) {
        self.page_turn += 1;
        self.change_theme(
            |theme| {
                theme.page_motion = kind;
                if theme.motion == Motion::Off {
                    theme.motion = Motion::Smooth;
                }
            },
            cx,
        );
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
            let list = drop_card("fonts")
                .bottom(px(33.))
                .left_0()
                .w(px(190.))
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.theme.fonts = None;
                    cx.notify();
                }))
                .children(rows);
            deferred(arrive("list", RISE, list))
        });
        let is_open = list.is_some();
        let used = shown_name(&self.theme.draft.font);
        let picker = field("font", None, used)
            .w_full()
            .overflow_hidden()
            .justify_between()
            .child(icon!("down").flex_shrink_0().size(px(11.)).text_color(rgb(muted_color())))
            .when(!is_open, |picker| {
                picker.on_click(cx.listener(|this, _, _, cx| this.toggle_fonts(cx)))
            });
        div().relative().w(px(174.)).min_w_0().child(picker).children(list)
    }
}

fn shown_name(font: &str) -> SharedString {
    font.trim_end_matches(" Text").to_owned().into()
}
