use crate::language::format_time;
use crate::main_window::{MainWindow, key};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_scan::{Finding, Status};

pub struct Appearance {
    pub icon: Svg,
    pub icon_color: u32,
    pub color: u32,
    pub status: &'static str,
    pub action: &'static str,
}

impl Appearance {
    pub fn choose(status: Status) -> Self {
        let (icon, icon_color, color, status, action) = match status {
            Status::Fixable => (
                icon!("alert"),
                caution_color(),
                good_color(),
                "status.fixable",
                "button.what_to_do",
            ),
            Status::Manual => (
                icon!("warning"),
                alert_color(),
                alert_color(),
                "status.manual",
                "button.what_to_do",
            ),
            Status::Unknown => (
                icon!("warning"),
                muted_color(),
                muted_color(),
                "status.unknown",
                "button.details",
            ),
            Status::Past => (
                icon!("clock"),
                muted_color(),
                muted_color(),
                "status.past",
                "button.details",
            ),
            Status::Hidden => (
                icon!("info"),
                muted_color(),
                muted_color(),
                "status.hidden",
                "button.details",
            ),
        };
        Self {
            icon,
            icon_color,
            color,
            status,
            action,
        }
    }
}

impl MainWindow {
    pub fn warning_row(&self, finding: &Finding, index: usize, cx: &mut Context<Self>) -> Div {
        let appearance = Appearance::choose(finding.status);
        let key = key(finding);
        let expanded = self
            .expanded
            .as_ref()
            .filter(|expanded| expanded.key == key);
        let chosen = finding.clone();
        let id = SharedString::from(format!("{}-{index}", finding.name));
        let action = button(id, ButtonKind::Plain, None, self.text(appearance.action)).on_click(
            cx.listener(move |this, _, _, cx| this.toggle_details(&chosen, cx)),
        );
        div()
            .when(index > 0, |row| row.border_t_1().border_color(line_color()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .h(px(62.))
                    .px(px(18.))
                    .child(
                        appearance
                            .icon
                            .size(px(20.))
                            .text_color(rgb(appearance.icon_color)),
                    )
                    .child(self.row_text(finding))
                    .child(badge(appearance.color, None, self.text(appearance.status)))
                    .child(action),
            )
            .children(expanded.map(|expanded| {
                self.details(finding, expanded.windows_message.clone(), cx)
            }))
    }

    fn row_text(&self, finding: &Finding) -> Div {
        div()
            .flex_1()
            .min_w_0()
            .child(title(14.5, self.finding_text(finding, |text| &text.title)).truncate())
            .child(muted(12.5).truncate().child(self.when_seen(finding)))
    }

    pub fn when_seen(&self, finding: &Finding) -> SharedString {
        let Some(last) = finding.last_seen else {
            return self.text("warnings.current");
        };
        let count = match finding.count {
            1 => self.text("warnings.once"),
            count => self.counted_text("warnings.repeated", count),
        };
        format!("{count} • {}", format_time(&self.translation, last)).into()
    }
}
