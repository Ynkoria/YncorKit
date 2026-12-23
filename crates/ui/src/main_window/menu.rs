use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::MainWindow;
use super::scene::MENU_WIDTH;

#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Home,
    Warnings,
    Wheel,
    Tools,
    Cleanup,
    Speed,
    Notes,
    Screenshots,
    History,
    Theme,
    Settings,
}

type MenuItem = (Page, &'static str, fn() -> Svg);

pub const MENU: &[MenuItem] = &[
    (Page::Home, "menu.home", || icon!("home")),
    (Page::Warnings, "menu.warnings", || {
        icon!("warning")
    }),
    (Page::Wheel, "menu.wheel", || icon!("wheel")),
    (Page::Tools, "menu.tools", || icon!("toolbox")),
    (Page::Speed, "menu.speed", || icon!("speed")),
    (Page::Notes, "menu.notes", || icon!("document")),
    (Page::Screenshots, "menu.screenshots", || icon!("picture")),
    (Page::History, "menu.history", || icon!("clock")),
    (Page::Theme, "menu.theme", || icon!("brush")),
    (Page::Settings, "menu.settings", || icon!("sliders")),
];

impl MainWindow {
    pub fn menu(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let streaming = self.streaming();
        let is_private = |page| matches!(page, Page::Notes | Page::Screenshots);
        let shown = MENU.iter().filter(|(page, _, _)| !(streaming && is_private(*page)));
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(5.7))
            .w(px(MENU_WIDTH))
            .pt(px(27.5))
            .children(shown.map(|row| self.menu_item(row, cx)))
    }

    fn menu_item(&self, &(page, name, icon): &MenuItem, cx: &mut Context<Self>) -> Stateful<Div> {
        let selected = self.page == page || (self.page == Page::Cleanup && page == Page::Tools);
        let text = self.text(name);
        let problems = self.scan.problems().count();
        let icon_color = rgb(if selected { highlight_color() } else { tone(0xacacaf) });
        div()
            .id(name)
            .role(Role::Button)
            .aria_label(text.clone())
            .tab_index(0)
            .relative()
            .flex()
            .items_center()
            .gap(px(7.5))
            .h(px(39.))
            .pl(px(27.))
            .pr(px(if page == Page::Warnings { 39. } else { 10. }))
            .border_1()
            .border_color(transparent_black())
            .text_size(font_size(14.8))
            .cursor_pointer()
            .hover(|style| style.bg(fading(text_color(), 0x1c)))
            .focus_visible(|style| style.border_color(rgb(accent_color())))
            .when(selected, |row| row.bg(fading(highlight_color(), 0x4a)).children(selection_marks()))
            .when(selected && page == Page::Theme, |row| row.text_color(rgb(highlight_color())))
            .child(icon().flex_shrink_0().size(px(20.)).text_color(icon_color))
            .child(div().flex_1().min_w_0().truncate().child(text))
            .when(page == Page::Warnings && problems > 0, |row| row.child(counter(problems)))
            .on_click(cx.listener(move |this, _, _, cx| this.go_to(page, cx)))
    }
}

fn selection_marks() -> [Div; 3] {
    let line = || {
        div().absolute().left_0().w(px(MENU_WIDTH - 35.)).h(px(1.)).bg(fading(highlight_color(), 0xd0))
    };
    let mark = div()
        .absolute()
        .left_0()
        .top_0()
        .w(px(4.5))
        .h_full()
        .bg(rgb(tinted(0xebb3a8)))
        .shadow(glow(glow_color(), 0x90, 9.));
    [mark, line().top_0(), line().bottom_0()]
}

fn fading(color: u32, strength: u32) -> Background {
    blend(90., faded(color, strength), faded(color, 0))
}

fn counter(count: usize) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .min_w(px(20.))
        .h(px(20.))
        .px(px(5.))
        .rounded_full()
        .bg(rgb(accent_fill()))
        .shadow(glow(accent_color(), 0x60, 8.))
        .text_size(font_size(12.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(on_accent()))
        .child(count.to_string())
}
