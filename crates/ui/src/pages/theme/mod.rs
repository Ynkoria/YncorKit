mod effects;
mod presets;
mod preview;
mod tints;
mod writing;

use crate::main_window::{HEADER_HEIGHT, MENU_WIDTH, MainWindow, TITLE_HEIGHT};
use crate::style::*;
use gpui::*;
use yncorkit_platform::overlay;

const SIDE: f32 = 28.;
const TOP: f32 = 29.;
const GAP: f32 = 35.;
const CONTROLS_PART: f32 = 0.5615;
const LEAST_HEIGHT: f32 = 656.;

impl MainWindow {
    pub fn theme_page(
        &self,
        area: Stateful<Div>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let view = window.viewport_size();
        let width = f32::from(view.width) - MENU_WIDTH - 2. * SIDE;
        let height = (f32::from(view.height) - TITLE_HEIGHT - HEADER_HEIGHT).max(LEAST_HEIGHT);
        let controls = width * CONTROLS_PART;
        let heading = at(35., 40.)
            .flex_col()
            .items_start()
            .child(title(14.5, self.text("theme.studio")).text_color(rgb(tinted(0xdfb0a7))))
            .child(muted(13.5).child(self.text("theme.studio_hint")));
        let off = (!overlay::animations_enabled())
            .then(|| muted(12.5).truncate().child(self.text("theme.windows_off")));
        let left = div()
            .absolute()
            .left(px(SIDE))
            .top_0()
            .w(px(controls))
            .h(px(height))
            .child(heading)
            .child(self.section(109., "theme.presets"))
            .child(at(128., 102.).child(self.presets(cx)))
            .child(self.section(262., "theme.colors"))
            .children(self.tint_rows(cx))
            .child(self.section(405., "theme.effects"))
            .children(self.effects(cx))
            .child(self.section(561.5, "theme.writing").justify_between().children(off))
            .child(at(581., 29.).child(self.writing_row(cx)))
            .child(at(619., 29.).child(self.page_motion_row(cx)));
        let size = (width - controls - GAP, height - TOP - SIDE);
        let preview = self
            .theme_preview(size, cx)
            .absolute()
            .top(px(TOP))
            .left(px(SIDE + controls + GAP))
            .w(px(size.0))
            .h(px(size.1));
        area.p_0().child(div().relative().flex_shrink_0().h(px(height)).child(left).child(preview))
    }

    fn section(&self, middle: f32, name: &str) -> Div {
        at(middle - 12., 24.).child(title(14.5, self.text(name)))
    }
}

fn at(top: f32, height: f32) -> Div {
    div().absolute().left_0().right_0().top(px(top)).h(px(height)).flex().items_center()
}
