use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::MainWindow;
use super::scene::MENU_WIDTH;

const GUIDE: f32 = 32.;
const GUIDE_FROM: f32 = 1.;
const ROOMY: [f32; 2] = [35., 6.];
const TIGHT: [f32; 2] = [31., 2.];
const ROOMY_HEIGHT: f32 = 860.;

#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Home,
    Scan,
    Wheel,
    Tools,
    Cleanup,
    Startup,
    Performance,
    Speed,
    Recorder,
    Taskbar,
    Saved,
    Notes,
    Screenshots,
    Videos,
    Editor,
    History,
    Theme,
    Settings,
    Developer,
}

struct Item {
    page: Page,
    name: &'static str,
    icon: fn() -> Svg,
}

struct Group {
    page: Option<Page>,
    name: &'static str,
    icon: fn() -> Svg,
    items: &'static [Item],
}

const MENU: [Group; 6] = [
    Group { page: Some(Page::Home), name: "menu.home", icon: || icon!("home"), items: &[] },
    Group {
        page: Some(Page::Tools),
        name: "menu.tools",
        icon: || icon!("toolbox"),
        items: &[
            Item { page: Page::Scan, name: "menu.scan", icon: || icon!("scan") },
            Item { page: Page::Speed, name: "menu.speed", icon: || icon!("speed") },
            Item { page: Page::Cleanup, name: "menu.cleaning", icon: || icon!("clean") },
            Item { page: Page::Recorder, name: "menu.recorder", icon: || icon!("record") },
            Item { page: Page::Taskbar, name: "menu.taskbar", icon: || icon!("taskbar") },
            Item { page: Page::Performance, name: "menu.performance", icon: || icon!("gauge") },
            Item { page: Page::Startup, name: "menu.startup", icon: || icon!("fast") },
        ],
    },
    Group {
        page: Some(Page::Saved),
        name: "menu.saved",
        icon: || icon!("bookmark"),
        items: &[
            Item { page: Page::Notes, name: "menu.notes", icon: || icon!("document") },
            Item { page: Page::Screenshots, name: "menu.screenshots", icon: || icon!("picture") },
            Item { page: Page::Videos, name: "menu.videos", icon: || icon!("video") },
            Item { page: Page::Editor, name: "menu.editor", icon: || icon!("film") },
        ],
    },
    Group { page: Some(Page::History), name: "menu.history", icon: || icon!("clock"), items: &[] },
    Group {
        page: None,
        name: "menu.settings",
        icon: || icon!("gear"),
        items: &[
            Item { page: Page::Wheel, name: "menu.wheel", icon: || icon!("wheel") },
            Item { page: Page::Theme, name: "menu.theme", icon: || icon!("palette") },
            Item { page: Page::Settings, name: "menu.general", icon: || icon!("sliders") },
        ],
    },
    Group { page: Some(Page::Developer), name: "menu.developer", icon: || icon!("code"), items: &[] },
];

impl Group {
    fn is_private(&self) -> bool {
        self.items.iter().any(|item| item.page == Page::Notes)
    }

    fn contains(&self, page: Page) -> bool {
        self.items.iter().any(|item| item.page == page)
    }
}

impl Page {
    pub fn is_below(self, other: Self) -> bool {
        let place = |page| {
            MENU.iter()
                .flat_map(|group| group.page.into_iter().chain(group.items.iter().map(|item| item.page)))
                .position(|known| known == page)
        };
        place(self) > place(other)
    }
}

impl MainWindow {
    pub fn menu(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_roomy = window.viewport_size().height >= px(ROOMY_HEIGHT);
        let sizes = if is_roomy { ROOMY } else { TIGHT };
        let shown = MENU.iter().filter(|group| {
            let is_hidden = self.streaming() && group.is_private();
            !is_hidden && group.page.is_none_or(|page| self.is_offered(page))
        });
        let groups: Vec<_> = shown.map(|group| self.menu_group(group, sizes, cx)).collect();
        div()
            .id("menu")
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(5.5))
            .w(px(MENU_WIDTH))
            .pt(px(27.5))
            .pb(px(20.))
            .bg(menu_color())
            .border_r_1()
            .border_color(rgb(tone(0x47464b)))
            .overflow_y_scroll()
            .children(groups)
    }

    fn is_closed(&self, group: &Group) -> bool {
        self.settings.closed_groups.iter().any(|name| name == group.name)
    }

    fn toggle_group(&mut self, name: &str, cx: &mut Context<Self>) {
        let closed = &mut self.settings.closed_groups;
        let count = closed.len();
        closed.retain(|known| known != name);
        if closed.len() == count {
            closed.push(name.to_owned());
        }
        self.save_settings(cx);
        cx.notify();
    }

    fn menu_group(
        &self,
        group: &'static Group,
        [height, gap]: [f32; 2],
        cx: &mut Context<Self>,
    ) -> Div {
        let is_closed = self.is_closed(group);
        let heading = self.menu_heading(group, is_closed, cx);
        let offered = group.items.iter().filter(|item| !is_closed && self.is_offered(item.page));
        let offered: Vec<_> = offered.collect();
        let items: Vec<_> = offered.iter().map(|item| self.menu_item(item, height, cx)).collect();
        let guide = (!items.is_empty()).then(|| {
            let place = offered.iter().position(|item| item.page == self.page);
            let light = place.map(|index| {
                let light = div().bg(rgb(highlight_color())).shadow(glow(glow_color(), 0x60, 6.));
                div()
                    .absolute()
                    .left(px(GUIDE))
                    .top(px(index as f32 * (height + gap) + GUIDE_FROM))
                    .w(px(1.5))
                    .h(px(height - 2.))
                    .child(glide_alone(index, light))
            });
            let line = div()
                .absolute()
                .left(px(GUIDE))
                .top(px(GUIDE_FROM))
                .bottom(px(GUIDE_FROM))
                .w(px(1.))
                .bg(rgb(tone(0x4b4a4f)));
            div()
                .relative()
                .flex()
                .flex_col()
                .gap(px(gap))
                .mt(px(gap))
                .mb(px(1.5))
                .child(line)
                .children(light)
                .children(items)
        });
        div().flex().flex_col().flex_shrink_0().child(heading).children(guide)
    }

    fn menu_heading(
        &self,
        group: &'static Group,
        is_closed: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let page = self.page;
        let selected = group.page == Some(page) || (is_closed && group.contains(page));
        let text = self.text(group.name);
        let icon_color = rgb(if selected { highlight_color() } else { tone(0xacacaf) });
        let mark = selected.then(|| {
            let mark = div().bg(fading(highlight_color(), 0x4a)).children(selection_marks());
            glide("menu", group.name, mark)
        });
        let arrow = (!group.items.is_empty()).then(|| {
            let icon = if is_closed { icon!("closed") } else { icon!("open") };
            div()
                .id("arrow")
                .role(Role::Button)
                .aria_label(text.clone())
                .tab_index(0)
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .size(px(26.))
                .rounded(corner_size(6.))
                .hover(|style| style.bg(shade(0x20)))
                .focus_visible(|style| style.bg(shade(0x20)))
                .child(icon.size(px(14.)).text_color(rgb(tone(0xb4b2b6))))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.toggle_group(group.name, cx);
                }))
        });
        div()
            .id(group.name)
            .role(Role::Button)
            .aria_label(text.clone())
            .tab_index(0)
            .relative()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(7.5))
            .h(px(39.))
            .pl(px(22.))
            .pr(px(15.))
            .border_1()
            .border_color(transparent_black())
            .text_size(font_size(14.8))
            .cursor_pointer()
            .hover(|style| style.bg(fading(text_color(), 0x1c)))
            .focus_visible(|style| style.border_color(rgb(accent_color())))
            .children(mark)
            .child((group.icon)().flex_shrink_0().size(px(20.)).text_color(icon_color))
            .child(div().flex_1().min_w_0().truncate().child(text))
            .children(arrow)
            .on_click(cx.listener(move |this, _, _, cx| match group.page {
                Some(page) => this.go_to(page, cx),
                None => this.toggle_group(group.name, cx),
            }))
    }

    fn menu_item(
        &self,
        item: &'static Item,
        height: f32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let selected = self.page == item.page;
        let text = self.text(item.name);
        let color = highlight_color();
        let icon_color = rgb(if selected { color } else { tone(0xacacaf) });
        let mark = selected.then(|| {
            let mark = div()
                .rounded(corner_size(7.))
                .border_1()
                .border_color(faded(color, 0xc8))
                .bg(blend(90., faded(color, 0x48), faded(color, 0x0c)));
            glide("menu", item.name, mark)
        });
        div()
            .id(item.name)
            .role(Role::Button)
            .aria_label(text.clone())
            .tab_index(0)
            .flex()
            .flex_shrink_0()
            .items_center()
            .relative()
            .gap(px(7.))
            .h(px(height))
            .ml(px(40.))
            .mr(px(6.))
            .pl(px(7.))
            .pr(px(1.))
            .rounded(corner_size(7.))
            .border_1()
            .border_color(transparent_black())
            .text_size(font_size(13.8))
            .text_color(rgb(if selected { color } else { tone(0xd6d5d8) }))
            .cursor_pointer()
            .hover(|style| style.bg(shade(0x14)))
            .focus_visible(|style| style.border_color(rgb(accent_color())))
            .children(mark)
            .child((item.icon)().flex_shrink_0().size(px(18.)).text_color(icon_color))
            .child(div().flex_1().min_w_0().truncate().child(text))
            .on_click(cx.listener(move |this, _, _, cx| this.go_to(item.page, cx)))
    }
}

fn selection_marks() -> [Div; 3] {
    let line = || div().absolute().left_0().w_full().h(px(1.)).bg(fading(highlight_color(), 0xd0));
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
