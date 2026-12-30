use crate::main_window::{MainWindow, Tint};
use crate::style::*;
use crate::wheel::{Face, Moment, RING, margin};
use gpui::*;
use super::tints::field;
use yncorkit_colors::Color;

const PANEL_WIDTH: f32 = 116.;
const PANEL_HEIGHT: f32 = 197.;
const EDGE: f32 = 22.5;
const LEAST_WIDTH: f32 = 400.;

impl MainWindow {
    pub fn theme_preview(&self, (width, height): (f32, f32), cx: &mut Context<Self>) -> Div {
        let panel_left = width - EDGE - PANEL_WIDTH;
        let is_narrow = width < LEAST_WIDTH;
        let y = height * 0.511;
        let (ring, x) = if is_narrow {
            ((width * 0.36).min(height * 0.3), width / 2.)
        } else {
            let ring = ((panel_left - 2. * EDGE) / 2.).min(height * 0.3);
            (ring, panel_left / 2.)
        };
        let panel_top = y - PANEL_HEIGHT / 2.;
        let radius = ring / RING;
        let labels: Vec<_> = self
            .wheel
            .draft
            .slices
            .iter()
            .map(|tool| self.text(&format!("wheel.tool.{}", tool.name())))
            .collect();
        let face = Face {
            settings: &self.wheel.draft,
            labels: &labels,
            highlighted: Some(1),
            radius,
            moment: Moment::OPEN,
        };
        let face = div()
            .absolute()
            .left(px(x - radius - margin(radius)))
            .top(px(y - radius - margin(radius)))
            .child(face.view());
        let hint = self.text("theme.try_it").replace("{shortcut}", &self.wheel.draft.mouse);
        let card = panel()
            .child(
                div()
                    .absolute()
                    .left(px(17.))
                    .top(px(15.))
                    .child(title(14.5, self.text("theme.preview")))
                    .child(muted(13.).child(self.text("theme.preview_hint"))),
            )
            .child(face)
            .child(
                muted(13.5)
                    .absolute()
                    .bottom(px(15.))
                    .left_0()
                    .right_0()
                    .text_center()
                    .child(hint),
            );
        let place = div().absolute().left(px(panel_left)).top(px(panel_top)).w(px(PANEL_WIDTH));
        if is_narrow {
            card
        } else if self.theme.shows_chooser {
            card.child(connection((x + ring, y), (panel_left - 3., panel_top + 42.)))
                .child(place.child(self.sample_panel(cx)))
        } else {
            let open = field("show_chooser", None, self.text("wheel.tool.color_picker")).on_click(
                cx.listener(|this, _, _, cx| {
                    this.theme.shows_chooser = true;
                    cx.notify();
                }),
            );
            card.child(place.top(px(y - 14.)).child(open))
        }
    }

    fn sample_panel(&self, cx: &mut Context<Self>) -> Div {
        let used = self.theme.draft.accent;
        let small = |name| muted(9.8).child(self.text(name));
        let swatches = self.theme.draft.accents().into_iter().enumerate().map(|(index, color)| {
            self.tint(index + 100, color, color == used, Tint::Accent, cx)
                .size(px(16.5))
                .mr_0()
                .p(px(1.4))
                .overflow_hidden()
        });
        let swatches: Vec<_> = swatches.collect();
        let close = div()
            .id("hide_chooser")
            .role(Role::Button)
            .aria_label(self.text("colors.close"))
            .tab_index(0)
            .p(px(3.))
            .rounded(px(4.))
            .cursor_pointer()
            .hover(|style| style.bg(shade(0x24)))
            .focus_visible(|style| style.bg(shade(0x24)))
            .child(icon!("close").size(px(8.)).text_color(rgb(muted_color())))
            .on_click(cx.listener(|this, _, _, cx| {
                this.theme.shows_chooser = false;
                cx.notify();
            }));
        let sample = || {
            div()
                .flex()
                .flex_1()
                .h(px(17.))
                .items_center()
                .justify_center()
                .rounded(corner_size(4.))
                .border_1()
                .border_color(rgb(highlight_color()))
                .text_size(font_size(9.5))
        };
        let filled = sample()
            .border_color(rgb(accent_color()))
            .bg(rgb(accent_color()))
            .text_color(rgb(on_accent()))
            .child(self.text("theme.sample_filled"));
        let outlined = sample()
            .text_color(rgb(highlight_color()))
            .child(self.text("theme.sample_outlined"));
        div()
            .flex()
            .flex_col()
            .gap(px(5.))
            .min_h(px(PANEL_HEIGHT))
            .px(px(8.))
            .py(px(4.))
            .rounded(corner_size(7.))
            .border_1()
            .border_color(rgb(tone(0x55565c)))
            .bg(rgb(tone(0x2c2d32)))
            .shadow_md()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(15.))
                    .child(title(10., self.text("wheel.tool.color_picker")))
                    .child(close),
            )
            .child(self.theme.accent.clone())
            .child(small("theme.accent"))
            .child(div().flex().justify_between().mt(px(-2.)).children(swatches))
            .child(muted(9.8).child(Color::from(used).hex()))
            .child(div().h(px(1.)).flex_shrink_0().bg(line_color()))
            .child(title(9.8, self.text("theme.sample")).mt(px(1.)))
            .child(div().flex().gap(px(5.)).child(filled).child(outlined))
    }
}

fn connection(from: (f32, f32), to: (f32, f32)) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let color = rgb(highlight_color());
            let [start, end] = [from, to].map(|(x, y)| bounds.origin + point(px(x), px(y)));
            let middle = start.x + (end.x - start.x) / 2.;
            let bend = px(7.);
            let mut path = PathBuilder::stroke(px(1.2)).dash_array(&[px(3.), px(2.5)]);
            path.move_to(start);
            path.line_to(point(middle - bend, start.y));
            path.curve_to(point(middle, start.y - bend), point(middle, start.y));
            path.line_to(point(middle, end.y + bend));
            path.curve_to(point(middle + bend, end.y), point(middle, end.y));
            path.line_to(end);
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
            for dot in [start, end] {
                disc(dot, 3.2, color.into(), window);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}
