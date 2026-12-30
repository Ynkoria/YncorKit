use crate::pages::Appearance;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::super::control::leave_for;
use super::super::{Tool, WheelWindow};
use super::{Panel, rows};

const MAX_PROBLEMS: usize = 4;

impl WheelWindow {
    pub fn problem_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let accent = self.light();
        let count = main.scan.problems().count();
        let running = main.scan.is_running();
        let summary = match count {
            0 if running => main.text("home.scanning"),
            0 => main.text("home.no_problems"),
            count => main.counted_text("home.problems_found", count),
        };
        let action = main.text("button.what_to_do");
        let shown: Vec<_> = main
            .scan
            .problems()
            .take(MAX_PROBLEMS)
            .map(|finding| {
                let texts = (main.finding_text(finding, |text| &text.title), main.when_seen(finding));
                (finding.clone(), texts)
            })
            .collect();
        let more = count.saturating_sub(MAX_PROBLEMS);
        let more = (more > 0).then(|| main.counted_text("wheel.more_problems", more));
        let heading = rows::heading(main.text("wheel.system_state"), Some(summary));
        let again = main.text("home.scan");
        let scan = button("panel_scan", ButtonKind::Accent, Some(icon!("scan")), again)
            .when(running, |button| button.opacity(0.5))
            .on_click(cx.listener(|this, _, _, cx| {
                this.with_main(cx, |main, cx| {
                    if !main.scan.is_running() {
                        main.start_scan(cx);
                    }
                });
            }));
        let list: Vec<_> = shown
            .into_iter()
            .enumerate()
            .map(|(index, (finding, (text, seen)))| {
                let icon = Appearance::choose(finding.status).icon;
                let open = button(("problem", index), ButtonKind::Plain, None, action.clone())
                    .on_click(cx.listener(move |_, _, _, cx| {
                        let finding = finding.clone();
                        leave_for(
                            Box::new(move |main, _, cx| main.show_finding(&finding, cx)),
                            cx,
                        );
                    }));
                rows::row(icon, accent, text, seen).child(open)
            })
            .collect();
        rows::card()
            .child(heading.child(scan))
            .children(list)
            .children(more.map(rows::note))
    }

    pub fn quick_tools(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let accent = self.light();
        let main = panel.main.read(cx);
        let tools = [Tool::Speed, Tool::Cleanup, Tool::Internet];
        let tools = tools.map(|tool| (tool, main.text(&format!("wheel.tool.{}", tool.name()))));
        let tiles = tools.map(|(tool, name)| {
            div()
                .id(tool.name())
                .role(Role::Button)
                .aria_label(name.clone())
                .tab_index(0)
                .flex()
                .flex_1()
                .flex_basis(px(0.))
                .min_w_0()
                .items_center()
                .gap(px(9.))
                .h(px(44.))
                .px(px(12.))
                .rounded(corner_size(8.))
                .border_1()
                .border_color(shade(0x1c))
                .bg(shade(0x0d))
                .cursor_pointer()
                .hover(|style| style.bg(shade(0x24)))
                .focus_visible(|style| style.border_color(rgb(highlight_color())))
                .child(tool.icon().flex_shrink_0().size(px(18.)).text_color(rgb(accent)))
                .child(title(13., name).truncate())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.switch_panel(tool, window, cx);
                }))
        });
        rows::card().child(div().flex().gap(px(8.)).p(px(12.)).children(tiles))
    }
}
