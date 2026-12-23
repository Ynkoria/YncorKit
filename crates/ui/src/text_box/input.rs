use gpui::*;
use std::ops::Range;
use super::{LINE_HEIGHT, TextBox};

impl EntityInputHandler for TextBox {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.edit.from_utf16(&range);
        *adjusted = Some(self.edit.to_utf16(&range));
        self.edit.text.get(range).map(str::to_owned)
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.edit.to_utf16(&self.edit.selection()),
            reversed: self.edit.head < self.edit.anchor,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.composing.as_ref().map(|range| self.edit.to_utf16(range))
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.composing = None;
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.target(range);
        self.composing = None;
        self.edit.replace(range, text);
        self.changed(cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.target(range);
        self.edit.replace(range.clone(), text);
        self.composing = (!text.is_empty()).then_some(range.start..self.edit.head);
        self.changed(cx);
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.edit.from_utf16(&range);
        let origin = bounds.origin - self.scroll;
        let (start, end) = (self.place(range.start), self.place(range.end));
        Some(Bounds::from_corners(origin + start, origin + end + point(px(0.), px(LINE_HEIGHT))))
    }

    fn character_index_for_point(
        &mut self,
        position: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let index = self.index_at(position);
        Some(self.edit.to_utf16(&(0..index)).end)
    }
}

impl TextBox {
    fn target(&self, range: Option<Range<usize>>) -> Range<usize> {
        range
            .map(|range| self.edit.from_utf16(&range))
            .or_else(|| self.composing.clone())
            .unwrap_or_else(|| self.edit.selection())
    }
}
