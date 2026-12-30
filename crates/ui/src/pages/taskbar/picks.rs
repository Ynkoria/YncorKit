use crate::main_window::MainWindow;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;

const LIST_WIDTH: f32 = 230.;
const OPENER_AWAY: f32 = 34.;

type Act = Box<dyn Fn(&mut MainWindow, &mut Context<MainWindow>)>;

pub struct Pick {
    text: SharedString,
    is_used: bool,
    act: Act,
}

impl Pick {
    pub fn new(
        text: SharedString,
        is_used: bool,
        act: impl Fn(&mut MainWindow, &mut Context<MainWindow>) + 'static,
    ) -> Self {
        Self { text, is_used, act: Box::new(act) }
    }
}

pub struct Section {
    pub id: &'static str,
    pub icon: Svg,
    pub name: &'static str,
    pub summary: SharedString,
    pub has_more: bool,
    pub content: fn(&MainWindow, &mut Context<MainWindow>) -> Div,
}

impl MainWindow {
    pub fn picker(&self, id: &'static str, empty: &str, picks: Vec<Pick>, cx: &mut Context<Self>) -> Div {
        let is_open = self.bar.list == Some(id);
        let used = picks.iter().find(|pick| pick.is_used).map(|pick| pick.text.clone());
        let shown = used.unwrap_or_else(|| self.text(empty));
        let opener = div()
            .id(id)
            .role(Role::Button)
            .aria_label(shown.clone())
            .tab_index(0)
            .flex()
            .items_center()
            .gap(px(8.))
            .w_full()
            .h(px(30.))
            .px(px(11.))
            .rounded(corner_size(7.))
            .border_1()
            .border_color(if is_open { rgb(highlight_color()).into() } else { line_color() })
            .bg(faded(tone(0x2b2c31), 0xc0))
            .text_size(font_size(13.))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(tone(0x3a3b41))))
            .focus_visible(|style| style.border_color(rgb(text_color())))
            .child(div().flex_1().min_w_0().truncate().child(shown))
            .child(icon!("down").size(px(13.)).flex_shrink_0().text_color(rgb(muted_color())))
            .when(!is_open, |opener| {
                opener.on_click(cx.listener(move |this, _, _, cx| {
                    this.bar.list = Some(id);
                    cx.notify();
                }))
            });
        let list = is_open.then(|| {
            let rows = picks.into_iter().enumerate().map(|(place, pick)| {
                let Pick { text, is_used, act } = pick;
                menu_row(("pick", place), text, is_used).on_click(cx.listener(move |this, _, _, cx| {
                    this.bar.list = None;
                    act(this, cx);
                    cx.notify();
                }))
            });
            let rows: Vec<_> = rows.collect();
            let list = menu_list("picks").top(px(OPENER_AWAY)).left_0().w_full().children(rows);
            let list = list.on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.bar.list = None;
                cx.notify();
            }));
            deferred(arrive("picks", DROP, list)).with_priority(1)
        });
        div().relative().flex_shrink_0().w(px(LIST_WIDTH)).max_w_full().child(opener).children(list)
    }

    pub fn strip(&self, group: &'static str, picks: Vec<Pick>, marks: bool, cx: &mut Context<Self>) -> Div {
        let count = picks.len();
        let used = picks.iter().position(|pick| pick.is_used);
        let parts = picks.into_iter().enumerate().flat_map(|(place, pick)| {
            let Pick { text, is_used, act } = pick;
            let text = if is_used && marks { self.text("taskbar.look.used").replace("{name}", &text).into() } else { text };
            let part = sliding_segment(group, (group, place), None, SharedString::default(), is_used, highlight_color())
                .aria_label(text.clone())
                .min_w_0()
                .gap_0()
                .px(px(6.))
                .child(div().min_w_0().truncate().child(text))
                .on_click(cx.listener(move |this, _, _, cx| act(this, cx)));
            let is_beside = used.is_some_and(|used| used == place || used == place + 1);
            let line = (place + 1 < count).then(|| {
                let line = div().flex_shrink_0().w(px(1.)).h_full();
                if is_beside { line } else { line.bg(line_color()) }
            });
            [Some(part.into_any_element()), line.map(IntoElement::into_any_element)].into_iter().flatten()
        });
        segments().w_full().children(parts.collect::<Vec<_>>())
    }

    pub fn folded(&self, section: Section, cx: &mut Context<Self>) -> Div {
        let Section { id, icon, name, summary, has_more, content } = section;
        let is_open = self.bar.open == Some(id);
        let text = self.text(&format!("taskbar.tab.{name}"));
        let sign = if is_open { icon!("up") } else { icon!("down") };
        let color = if is_open { highlight_color() } else { muted_color() };
        let heading = div()
            .id(id)
            .role(Role::Button)
            .aria_label(text.clone())
            .aria_expanded(is_open)
            .tab_index(0)
            .flex()
            .items_center()
            .gap(px(13.))
            .h(px(52.))
            .px(px(18.))
            .rounded(corner_size(10.))
            .cursor_pointer()
            .hover(|style| style.bg(shade(0x0c)))
            .focus_visible(|style| style.bg(shade(0x18)))
            .child(icon.size(px(18.)).flex_shrink_0().text_color(rgb(color)))
            .child(title(14.5, text).flex_shrink_0())
            .child(muted(13.).flex_1().min_w_0().truncate().text_right().child(summary))
            .child(sign.size(px(15.)).flex_shrink_0().text_color(rgb(muted_color())))
            .on_click(cx.listener(move |this, _, _, cx| this.open_section(id, cx)));
        let body = is_open.then(|| {
            let content = content(self, cx);
            let more = has_more.then(|| self.more_button(cx));
            let body = div().flex().flex_col().gap(px(14.)).px(px(18.)).pt(px(6.)).pb(px(18.));
            arrive((id, 1_usize), [0., -6.], body.child(content).children(more))
        });
        panel().flex().flex_col().flex_shrink_0().child(heading).children(body)
    }

    pub fn more_button(&self, cx: &mut Context<Self>) -> Div {
        let shows_more = self.bar.shows_more;
        let (name, icon) =
            if shows_more { ("taskbar.less", icon!("up")) } else { ("taskbar.more", icon!("sliders")) };
        let button = button("bar_more", ButtonKind::Plain, Some(icon), self.text(name));
        div().flex().child(button.on_click(cx.listener(|this, _, _, cx| {
            this.bar.shows_more = !this.bar.shows_more;
            cx.notify();
        })))
    }
}
