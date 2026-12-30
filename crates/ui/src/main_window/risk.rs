use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::MainWindow;
use yncorkit_actions::Action;
use yncorkit_plugins::cleanup::Category;
use yncorkit_risk::{Assessment, Level, Operation};

impl MainWindow {
    fn has_disk_problem(&self) -> bool {
        self.scan.problems().any(|finding| finding.is_disk_problem())
    }

    pub fn action_risk(&self, action: Action) -> Assessment {
        Assessment::of(&[action.step()], self.has_disk_problem())
    }

    pub fn category_risk(&self, category: &Category) -> Assessment {
        Assessment::of(&[category.place.step()], self.has_disk_problem())
    }

    pub fn cleanup_risk(&self) -> Assessment {
        let chosen = self.cleanup.iter().flat_map(|cleanup| cleanup.chosen());
        let steps: Vec<_> = chosen.map(|category| category.place.step()).collect();
        Assessment::of(&steps, self.has_disk_problem())
    }

    pub fn risk_badge(&self, level: Level) -> Div {
        let color = match level {
            Level::Low => good_color(),
            Level::Medium => caution_color(),
            Level::High | Level::Forbidden => alert_color(),
        };
        badge(color, None, self.text(&format!("risk.{}", level.name())))
            .h(px(20.))
            .px(px(7.))
            .text_size(font_size(11.))
    }

    pub fn operation_text(&self, operation: Operation) -> SharedString {
        self.text(&format!("risk.operation.{}", operation.name()))
    }

    pub fn risk_details(&self, risk: &Assessment) -> Div {
        let operations = risk.told_operations().map(|operation| self.operation_text(operation));
        let reasons = risk
            .reasons
            .iter()
            .map(|reason| self.text(&format!("risk.reason.{}", reason.name())));
        let lines = operations.chain(reasons).map(|text| muted(12.5).child(text));
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(div().flex().child(self.risk_badge(risk.level)))
            .children(lines)
    }

    pub fn risky_button(
        &self,
        id: &'static str,
        text: SharedString,
        risk: &Assessment,
        cx: &mut Context<Self>,
        run: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let button = button(id, ButtonKind::Accent, None, text);
        if !risk.allows(self.consent) {
            return button.opacity(0.4).tab_stop(false);
        }
        button.on_click(cx.listener(move |this, _, _, cx| {
            run(this, cx);
            this.close_dialog(cx);
        }))
    }
}

#[cfg(test)]
mod tests {
    use yncorkit_plugins::cleanup::Place;
    use yncorkit_risk::{Assessment, Level};

    #[test]
    fn the_app_decides_how_risky_a_place_is() {
        let level = |place: Place, disk_problem| {
            Assessment::of(&[place.step()], disk_problem).level
        };
        assert_eq!(level(Place::UserTemp, false), Level::High);
        assert_eq!(level(Place::BrowserCookies, false), Level::High);
        assert_eq!(level(Place::Downloads, false), Level::Medium);
        assert_eq!(level(Place::Downloads, true), Level::High);
        assert_eq!(level(Place::RecycleBin, false), Level::High);
        assert_eq!(level(Place::OldWindows, false), Level::Forbidden);
    }
}
