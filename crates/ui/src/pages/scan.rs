use crate::main_window::MainWindow;
use crate::style::*;
use gpui::*;

impl MainWindow {
    pub fn scan_page(&self, area: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let heading = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .child(title(22., self.text("menu.scan")))
            .child(self.period_picker(cx));
        let area = area.child(heading).child(self.summary(cx));
        self.all_warnings(area, cx)
    }
}
