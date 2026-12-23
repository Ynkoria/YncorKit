use crate::main_window::MainWindow;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;

struct Picture {
    back: (u32, u32),
    curve: u32,
    outer: (u32, u32),
    outer_line: u32,
    inner: u32,
    inner_line: u32,
    glow: u32,
}

impl Picture {
    fn new(base: Base) -> Self {
        let line = base.colors().1;
        match base {
            Base::Graphite => Self {
                back: (0x3a3236, 0x26252a),
                curve: 0xd9a196,
                outer: (0xd49c90, 0xecbcb0),
                outer_line: 0xe8bbb0,
                inner: 0x393a3e,
                inner_line: 0x6b5450,
                glow: 0x30,
            },
            Base::Onyx => Self {
                back: (0x1f1b12, 0x0f0e0c),
                curve: 0xc0a04b,
                outer: (0x191815, 0x24221d),
                outer_line: line,
                inner: 0x1b1a17,
                inner_line: line,
                glow: 0x38,
            },
            Base::Obsidian => Self {
                back: (0x262627, 0x1b1b1c),
                curve: 0x3a3a3c,
                outer: (0x252526, 0x2c2c2e),
                outer_line: 0x424244,
                inner: 0x2f2f31,
                inner_line: 0x454547,
                glow: 0,
            },
            Base::Neon => Self {
                back: (0x1a1238, 0x0d0b22),
                curve: 0x6fb6ee,
                outer: (0x1a1033, 0x241242),
                outer_line: 0xe42fd0,
                inner: 0x12183a,
                inner_line: line,
                glow: 0x60,
            },
            Base::Ice => Self {
                back: (0xc3d3dc, 0xa9bfcb),
                curve: 0xe8f3f8,
                outer: (0xbccfd9, 0xd2e0e7),
                outer_line: 0xf0f8fb,
                inner: 0xdbe7ed,
                inner_line: 0xf7fcfe,
                glow: 0x30,
            },
        }
    }

    fn view(self) -> Div {
        let back = blend(150., rgb(self.back.0), rgb(self.back.1));
        let shapes = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let at = |x: f32, y: f32| {
                    bounds.origin + point(bounds.size.width * x, bounds.size.height * y)
                };
                let (middle, end) = (at(0.42, 0.5), at(0.49, 0.02));
                let start = at(0.01, 0.64);
                self.line(self.curve, window, |path| {
                    path.move_to(start);
                    path.curve_to(end, middle);
                });
                let fill = blend(120., rgb(self.outer.0), rgb(self.outer.1));
                self.sheet(at(0.27, 0.31), at(1., 1.), 8., fill, self.outer_line, window);
                self.sheet(at(0.55, 0.63), at(1., 1.), 6., rgb(self.inner).into(), self.inner_line, window);
            },
        );
        div().flex_1().rounded(px(5.)).bg(back).child(shapes.size_full())
    }

    fn line(&self, color: u32, window: &mut Window, draw: impl Fn(&mut PathBuilder)) {
        for (width, alpha) in [(6., self.glow / 2), (3., self.glow), (1.2, 0xff)] {
            let mut path = PathBuilder::stroke(px(width));
            draw(&mut path);
            if alpha > 0 && let Ok(path) = path.build() {
                window.paint_path(path, faded(color, alpha));
            }
        }
    }

    fn sheet(
        &self,
        first: Point<Pixels>,
        last: Point<Pixels>,
        corner: f32,
        fill: Background,
        line: u32,
        window: &mut Window,
    ) {
        let edge = |path: &mut PathBuilder| {
            path.move_to(point(first.x, last.y));
            path.line_to(point(first.x, first.y + px(corner)));
            path.curve_to(point(first.x + px(corner), first.y), first);
            path.line_to(point(last.x, first.y));
        };
        let mut area = PathBuilder::fill();
        edge(&mut area);
        area.line_to(point(last.x, last.y - px(5.)));
        area.curve_to(point(last.x - px(5.), last.y), last);
        area.close();
        if let Ok(area) = area.build() {
            window.paint_path(area, fill);
        }
        self.line(line, window, edge);
    }
}

impl MainWindow {
    pub fn presets(&self, cx: &mut Context<Self>) -> Div {
        let chosen = self.theme.draft.base;
        let cards = Base::ALL.map(|base| {
            let text = self.text(&format!("theme.preset.{}", base.name()));
            let mark = div()
                .absolute()
                .top(px(14.))
                .right(px(14.))
                .size(px(14.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(rgb(highlight_color()))
                .child(icon!("check").size(px(10.)).text_color(rgb(on_highlight())));
            div()
                .id(base.name())
                .role(Role::Button)
                .aria_label(text.clone())
                .tab_index(0)
                .relative()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .h_full()
                .pt(px(8.))
                .px(px(7.5))
                .rounded(corner_size(9.))
                .border_1()
                .border_color(rgb(tone(0x47474d)))
                .bg(rgb(tone(0x2d2c31)))
                .cursor_pointer()
                .hover(|style| style.bg(rgb(tone(0x37363c))))
                .focus_visible(|style| style.border_color(rgb(text_color())))
                .child(Picture::new(base).view())
                .child(
                    div()
                        .flex()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .h(px(26.))
                        .mx(px(-7.))
                        .line_height(px(12.))
                        .text_center()
                        .text_size(font_size(10.6))
                        .child(div().min_w_0().child(text)),
                )
                .when(base == chosen, |card| {
                    card.border_2()
                        .pt(px(7.))
                        .px(px(6.5))
                        .border_color(rgb(highlight_color()))
                        .bg(chosen_color(accent_color()))
                        .shadow(glow(glow_color(), 0x60, 12.))
                        .child(mark)
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.change_theme(|theme| theme.choose_base(base), cx);
                }))
        });
        div().flex().size_full().gap(px(11.3)).children(cards)
    }
}
