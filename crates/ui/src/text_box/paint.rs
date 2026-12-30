use crate::style::*;
use gpui::*;
use super::{LINE_HEIGHT, Row, TextBox};
use yncorkit_platform::journal;

struct Prepared {
    rows: Vec<Row>,
    origin: Point<Pixels>,
    caret: Bounds<Pixels>,
    selection: Vec<Bounds<Pixels>>,
}

impl TextBox {
    pub fn text_area(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let prepared_box = cx.entity();
        let painted_box = cx.entity();
        canvas(
            move |bounds, window, cx| prepared_box.update(cx, |this, _| this.prepare(bounds, window)),
            move |bounds, prepared, window, cx| {
                let focus = painted_box.read(cx).focus.clone();
                window.handle_input(&focus, ElementInputHandler::new(bounds, painted_box), cx);
                let mask = Some(ContentMask { bounds });
                window.with_content_mask(mask, |window| {
                    paint(prepared, focus.is_focused(window), window, cx);
                });
            },
        )
        .flex_1()
        .h_full()
    }

    fn prepare(&mut self, bounds: Bounds<Pixels>, window: &mut Window) -> Prepared {
        let empty = self.edit.text.is_empty();
        let shaped = if empty {
            vec![Row { start: 0, line: shape(self.hint.clone(), muted_color(), window) }]
        } else {
            let mut start = 0;
            let lines = self.edit.text.split('\n').map(|text| {
                let row = Row { start, line: shape(text.to_owned().into(), text_color(), window) };
                start += text.len() + 1;
                row
            });
            lines.collect()
        };
        self.rows = if empty { Vec::new() } else { shaped.clone() };
        let head = self.place(self.edit.head);
        let hidden = |size: Pixels, visible: Pixels| (size - visible.max(px(0.))).max(px(0.));
        let first = hidden(head.x, bounds.size.width - px(2.));
        self.scroll.x = self.scroll.x.clamp(first, head.x);
        let first = hidden(head.y + px(LINE_HEIGHT), bounds.size.height).min(head.y);
        self.scroll.y = self.scroll.y.clamp(first, head.y);
        self.bounds = bounds;
        let origin = bounds.origin - self.scroll;
        Prepared {
            origin,
            caret: Bounds::new(origin + head, size(px(1.5), px(LINE_HEIGHT))),
            selection: self.selected_areas(origin),
            rows: shaped,
        }
    }

    fn selected_areas(&self, origin: Point<Pixels>) -> Vec<Bounds<Pixels>> {
        let selection = self.edit.selection();
        let areas = self.rows.iter().enumerate().filter_map(|(number, row)| {
            let start = selection.start.max(row.start);
            let end = selection.end.min(row.start + row.line.len());
            (start < end).then(|| {
                let left = row.line.x_for_index(start - row.start);
                let right = row.line.x_for_index(end - row.start);
                let corner = point(left, px(LINE_HEIGHT * number as f32));
                Bounds::new(origin + corner, size(right - left, px(LINE_HEIGHT)))
            })
        });
        areas.collect()
    }
}

fn shape(text: SharedString, color: u32, window: &Window) -> ShapedLine {
    let style = window.text_style();
    let run = TextRun {
        len: text.len(),
        font: style.font(),
        color: rgb(color).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let font_size = style.font_size.to_pixels(window.rem_size());
    window.text_system().shape_line(text, font_size, &[run], None)
}

fn paint(prepared: Prepared, focused: bool, window: &mut Window, cx: &mut App) {
    if focused {
        for area in prepared.selection {
            window.paint_quad(fill(area, faded(accent_color(), 0x55)));
        }
    }
    let height = px(LINE_HEIGHT);
    for (number, row) in prepared.rows.iter().enumerate() {
        let origin = prepared.origin + point(px(0.), height * number as f32);
        if let Err(error) = row.line.paint(origin, height, TextAlign::Left, None, window, cx) {
            journal::note(format_args!("Could not draw the text: {error}"));
        }
    }
    if focused {
        window.paint_quad(fill(prepared.caret, rgb(accent_color())));
    }
}
