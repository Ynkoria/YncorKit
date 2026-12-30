use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use std::time::{Duration, SystemTime};
use super::{MainWindow, Page};

const MAX_KEPT: usize = 30;
const WIDTH: f32 = 313.;
const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;

#[derive(Clone, Copy, PartialEq)]
pub enum Topic {
    Scan,
    Tool,
    Cleanup,
    Mod,
    Wheel,
    Video,
}

impl Topic {
    fn icon(self) -> Svg {
        match self {
            Self::Scan => icon!("alert"),
            Self::Tool => icon!("toolbox"),
            Self::Cleanup => icon!("clean"),
            Self::Mod => icon!("plugin"),
            Self::Wheel => icon!("keyboard"),
            Self::Video => icon!("video"),
        }
    }

    fn page(self) -> Page {
        match self {
            Self::Scan => Page::Home,
            Self::Tool | Self::Cleanup => Page::History,
            Self::Mod => Page::Developer,
            Self::Wheel => Page::Wheel,
            Self::Video => Page::Recorder,
        }
    }
}

struct Notification {
    topic: Topic,
    text: SharedString,
    detail: Option<SharedString>,
    time: SystemTime,
    is_new: bool,
}

#[derive(Default)]
pub struct Notifications {
    list: Vec<Notification>,
    is_open: bool,
}

impl Notifications {
    fn new_count(&self) -> usize {
        self.list.iter().filter(|known| known.is_new).count()
    }

    pub fn add(&mut self, topic: Topic, text: SharedString, detail: Option<SharedString>) {
        if matches!(topic, Topic::Scan | Topic::Wheel | Topic::Video) {
            let is_known = |known: &Notification| {
                known.topic == topic && known.text == text && known.detail == detail
            };
            if self.list.iter().any(is_known) {
                return;
            }
            self.forget(topic);
        }
        let time = SystemTime::now();
        self.list.insert(0, Notification { topic, text, detail, time, is_new: true });
        self.list.truncate(MAX_KEPT);
    }

    pub fn forget(&mut self, topic: Topic) {
        self.list.retain(|known| known.topic != topic);
    }

    pub fn close(&mut self) -> bool {
        std::mem::take(&mut self.is_open)
    }
}

fn age(passed: Duration) -> (&'static str, usize) {
    match passed.as_secs() {
        seconds if seconds < MINUTE => ("notifications.now", 0),
        seconds if seconds < HOUR => ("notifications.minutes", (seconds / MINUTE) as usize),
        seconds if seconds < DAY => ("notifications.hours", (seconds / HOUR) as usize),
        seconds => ("notifications.days", (seconds / DAY) as usize),
    }
}

impl MainWindow {
    pub fn scan_finished(&mut self) {
        match self.scan.problems().count() {
            0 => self.notifications.forget(Topic::Scan),
            count => {
                let text = self.counted_text("header.warnings_found", count);
                self.notifications.add(Topic::Scan, text, None);
            }
        }
    }

    pub fn show_warnings(&mut self, cx: &mut Context<Self>) {
        self.go_to(Page::Home, cx);
        self.shows_all_warnings = true;
        cx.notify();
    }

    pub fn bell(&self, cx: &mut Context<Self>) -> Div {
        let count = self.notifications.new_count();
        let is_open = self.notifications.is_open;
        let badge = (count > 0).then(|| {
            div()
                .absolute()
                .top(px(-3.))
                .right(px(-4.))
                .flex()
                .items_center()
                .justify_center()
                .min_w(px(17.))
                .h(px(17.))
                .px(px(4.))
                .rounded_full()
                .bg(rgb(0xd9534f))
                .text_size(font_size(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(white())
                .child(count.to_string())
        });
        let bell = div()
            .id("bell")
            .role(Role::Button)
            .aria_label(self.text("notifications.title"))
            .tab_index(0)
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .size(px(30.))
            .rounded(corner_size(8.))
            .cursor_pointer()
            .hover(|style| style.bg(shade(0x18)))
            .focus_visible(|style| style.bg(shade(0x24)))
            .child(icon!("bell").size(px(22.)).text_color(rgb(highlight_color())))
            .children(badge)
            .when(!is_open, |bell| {
                bell.on_click(cx.listener(|this, _, _, cx| {
                    this.notifications.is_open = true;
                    cx.notify();
                }))
            });
        let list = is_open.then(|| deferred(arrive("list", DROP, self.notification_list(cx))).with_priority(1));
        div().relative().flex_shrink_0().child(bell).children(list)
    }

    fn notification_list(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let rows: Vec<_> = (0..self.notifications.list.len())
            .map(|index| self.notification_row(index, cx))
            .collect();
        let read = (self.notifications.new_count() > 0).then(|| {
            div()
                .id("mark_read")
                .role(Role::Button)
                .aria_label(self.text("notifications.mark_read"))
                .tab_index(0)
                .text_size(font_size(12.5))
                .text_color(rgb(muted_color()))
                .cursor_pointer()
                .hover(|style| style.text_color(rgb(text_color())))
                .focus_visible(|style| style.text_color(rgb(highlight_color())))
                .child(self.text("notifications.mark_read"))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.notifications.list.iter_mut().for_each(|known| known.is_new = false);
                    cx.notify();
                }))
        });
        let empty = rows.is_empty().then(|| {
            muted(13.).py(px(16.)).child(self.text("notifications.empty"))
        });
        let heading = title(13., self.text("notifications.title"))
            .text_color(rgb(highlight_color()));
        div()
            .id("notifications")
            .absolute()
            .top(px(44.))
            .left(px(15. - WIDTH / 2.))
            .w(px(WIDTH))
            .occlude()
            .flex()
            .flex_col()
            .rounded(corner_size(10.))
            .border_1()
            .border_color(rgb(tone(0x55545a)))
            .bg(rgb(tone(0x2e2c31)))
            .shadow_lg()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.notifications.close();
                cx.notify();
            }))
            .child(pointer())
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_between()
                    .h(px(41.))
                    .px(px(16.))
                    .border_b_1()
                    .border_color(line_color())
                    .child(heading)
                    .children(read),
            )
            .child(
                div()
                    .id("notification_rows")
                    .flex()
                    .flex_col()
                    .max_h(px(330.))
                    .overflow_y_scroll()
                    .px(px(16.))
                    .children(rows)
                    .children(empty),
            )
    }

    fn notification_row(&self, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let known = &self.notifications.list[index];
        let topic = known.topic;
        let (name, count) = age(known.time.elapsed().unwrap_or_default());
        let is_hidden = self.streaming() && topic == Topic::Mod;
        let (text, detail) = if is_hidden {
            (self.text("menu.developer"), Some(self.text("privacy.hidden_while_streaming")))
        } else {
            (known.text.clone(), known.detail.clone())
        };
        let strength = if known.is_new { highlight_color() } else { muted_color() };
        div()
            .id(("notification", index))
            .role(Role::Button)
            .aria_label(text.clone())
            .tab_index(0)
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(10.))
            .min_h(px(46.))
            .py(px(7.))
            .when(index > 0, |row| row.border_t_1().border_color(line_color()))
            .cursor_pointer()
            .hover(|style| style.bg(shade(0x0c)))
            .focus_visible(|style| style.bg(shade(0x18)))
            .child(topic.icon().flex_shrink_0().size(px(19.)).text_color(rgb(strength)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().text_size(font_size(13.5)).truncate().child(text))
                    .children(detail.map(|detail| muted(12.).truncate().child(detail))),
            )
            .child(muted(12.).flex_shrink_0().child(self.counted_text(name, count)))
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(known) = this.notifications.list.get_mut(index) {
                    known.is_new = false;
                }
                this.notifications.close();
                match topic {
                    Topic::Scan => this.show_warnings(cx),
                    _ => this.go_to(topic.page(), cx),
                }
            }))
    }
}

fn pointer() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let at = |x: f32, y: f32| bounds.origin + point(px(x), px(y));
            let mut fill = PathBuilder::fill();
            fill.move_to(at(0., 9.));
            fill.line_to(at(8., 0.));
            fill.line_to(at(16., 9.));
            fill.close();
            if let Ok(fill) = fill.build() {
                window.paint_path(fill, rgb(tone(0x2e2c31)));
            }
            let mut line = PathBuilder::stroke(px(1.));
            line.move_to(at(0., 8.));
            line.line_to(at(8., 0.));
            line.line_to(at(16., 8.));
            if let Ok(line) = line.build() {
                window.paint_path(line, rgb(tone(0x55545a)));
            }
        },
    )
    .absolute()
    .top(px(-8.))
    .left(px(WIDTH / 2. - 9.))
    .w(px(16.))
    .h(px(9.))
}

#[cfg(test)]
mod tests {
    use super::{Notifications, Topic, age};
    use std::time::Duration;

    #[test]
    fn the_same_scan_result_is_told_once() {
        let mut known = Notifications::default();
        known.add(Topic::Scan, "4".into(), None);
        known.list[0].is_new = false;
        known.add(Topic::Scan, "4".into(), None);
        assert_eq!((known.list.len(), known.new_count()), (1, 0));
        known.add(Topic::Scan, "5".into(), None);
        assert_eq!((known.list.len(), known.new_count()), (1, 1));
        known.add(Topic::Tool, "a".into(), None);
        known.add(Topic::Tool, "a".into(), None);
        assert_eq!(known.new_count(), 3);
    }

    #[test]
    fn ages_are_rounded_down() {
        let text = |seconds| age(Duration::from_secs(seconds));
        assert_eq!(text(59), ("notifications.now", 0));
        assert_eq!(text(600), ("notifications.minutes", 10));
        assert_eq!(text(7199), ("notifications.hours", 1));
        assert_eq!(text(200_000), ("notifications.days", 2));
    }
}
