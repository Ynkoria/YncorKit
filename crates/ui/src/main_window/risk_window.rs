use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::MainWindow;
use yncorkit_risk::{Assessment, Operation, Reason, Undoing};

impl MainWindow {
    pub fn risk_window(
        &self,
        risk: &Assessment,
        heading: SharedString,
        effects: Div,
        run: Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let name = self.text("risk.title");
        let line = || div().h(px(1.)).bg(line_color());
        let top = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(22.))
            .py(px(14.))
            .child(icon!("shield").size(px(22.)).text_color(rgb(alert_color())))
            .child(div().flex_1().child(title(17., name.clone())));
        let task = panel()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(16.))
            .child(title(14., heading))
            .child(effects.text_size(font_size(13.)));
        let cancel = button("cancel", ButtonKind::Plain, None, self.text("button.cancel"))
            .on_click(cx.listener(|this, _, _, cx| this.close_dialog(cx)));
        div()
            .id("dialog")
            .role(Role::Dialog)
            .aria_label(name)
            .track_focus(&self.dialog_focus)
            .flex()
            .flex_col()
            .w(px(680.))
            .max_w(relative(0.94))
            .max_h(relative(0.94))
            .rounded(corner_size(14.))
            .border_1()
            .border_color(line_color())
            .bg(rgb(surface_color()))
            .child(top)
            .child(line())
            .child(
                div()
                    .id("risk")
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap(px(14.))
                    .px(px(22.))
                    .py(px(16.))
                    .children(self.worst_case(risk))
                    .child(self.risk_summary(risk))
                    .child(task),
            )
            .child(line())
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .px(px(22.))
                    .py(px(14.))
                    .child(div().flex_1().min_w_0().children(self.consent_box(risk, cx)))
                    .child(cancel)
                    .child(run),
            )
    }

    fn worst_case(&self, risk: &Assessment) -> Option<Div> {
        let worst = risk.worst()?;
        let text = self.text(&format!("risk.worst.{}", worst.name()));
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(muted(12.5).child(self.text("risk.worst_case")))
                .child(title(16., text)),
        )
    }

    fn risk_summary(&self, risk: &Assessment) -> Div {
        let color = alert_color();
        let score = self.text("risk.score").replace("{score}", &risk.score.to_string());
        let level = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .w(px(170.))
            .child(
                badge(color, Some(icon!("alert")), self.text(&format!("risk.{}", risk.level.name())))
                    .h(px(32.))
                    .px(px(14.))
                    .text_size(font_size(14.5))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(muted(12.5).child(SharedString::from(score)));
        div()
            .flex()
            .gap(px(16.))
            .p(px(14.))
            .rounded(corner_size(12.))
            .border_1()
            .border_color(faded(color, 0x99))
            .bg(faded(color, 0x14))
            .child(level)
            .child(div().w(px(1.)).bg(line_color()))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(7.))
                    .children(self.operation_rows(risk))
                    .children(facts(risk).into_iter().map(|(texts, is_fine)| self.fact_row(texts.map(|name| self.text(name)), is_fine))),
            )
    }

    fn operation_rows(&self, risk: &Assessment) -> impl Iterator<Item = Div> {
        const MAX_SHOWN: usize = 3;
        risk.told_operations().take(MAX_SHOWN).map(|operation| {
            let points = operation.points().to_string();
            let points = self.text("risk.points").replace("{points}", &points);
            self.fact_row([self.operation_text(operation), points.into()], operation == Operation::Read)
        })
    }

    fn fact_row(&self, [name, value]: [SharedString; 2], is_fine: bool) -> Div {
        let (mark, color) = if is_fine {
            (icon!("check"), good_color())
        } else {
            (icon!("warning"), caution_color())
        };
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .text_size(font_size(13.))
            .child(div().flex_shrink_0().font_weight(FontWeight::SEMIBOLD).child(name))
            .child(div().flex_1().min_w_0().child(value))
            .child(mark.flex_shrink_0().size(px(16.)).text_color(rgb(color)))
    }

    fn consent_box(&self, risk: &Assessment, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        risk.needs_consent().then(|| {
            checkbox("consent", self.consent, self.text("risk.consent"))
                .text_size(font_size(13.5))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.consent = !this.consent;
                    cx.notify();
                }))
        })
    }
}

type Fact = ([&'static str; 2], bool);

fn facts(risk: &Assessment) -> Vec<Fact> {
    let undo = match risk.undoing {
        Undoing::Never => ("risk.undo_no", false),
        Undoing::Partly => ("risk.undo_partly", false),
        Undoing::Whole => ("risk.undo_yes", true),
        Undoing::Unneeded => ("risk.undo_unneeded", true),
    };
    let system = if risk.does(Operation::ChangeSetting) {
        ("risk.system_setting", false)
    } else if risk.does(Operation::Interrupt) {
        ("risk.system_running", false)
    } else {
        ("risk.system_none", true)
    };
    let permission = if risk.has(Reason::Administrator) {
        ("risk.permission_needed", false)
    } else {
        ("risk.permission_none", true)
    };
    let files = if risk.has(Reason::Personal) {
        ("risk.files_touched", false)
    } else {
        ("risk.files_untouched", true)
    };
    let disk = risk.has(Reason::DiskProblem).then_some(("risk.disk_problem", false));
    let rows = [
        ("risk.undo", Some(undo)),
        ("risk.system", Some(system)),
        ("risk.permission", Some(permission)),
        ("risk.files", Some(files)),
        ("risk.disk", disk),
    ];
    rows.into_iter()
        .filter_map(|(name, value)| value.map(|(value, is_fine)| ([name, value], is_fine)))
        .collect()
}
