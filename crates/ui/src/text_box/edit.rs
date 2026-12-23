use std::ops::Range;

#[derive(Default)]
pub struct TextEdit {
    pub text: String,
    pub anchor: usize,
    pub head: usize,
    pub has_lines: bool,
}

impl TextEdit {
    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }

    pub fn selected_text(&self) -> &str {
        &self.text[self.selection()]
    }

    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.head = self.text.len();
    }

    pub fn replace(&mut self, range: Range<usize>, text: &str) {
        let text = if self.has_lines {
            text.replace("\r\n", "\n").replace('\r', "\n")
        } else {
            text.replace(['\r', '\n'], " ")
        };
        self.text.replace_range(range.clone(), &text);
        self.head = range.start + text.len();
        self.anchor = self.head;
    }

    pub fn delete(&mut self, forward: bool) {
        let mut range = self.selection();
        if range.is_empty() {
            let other = self.neighbor(forward);
            range = range.start.min(other)..range.end.max(other);
        }
        self.replace(range, "");
    }

    pub fn step(&mut self, forward: bool, extend: bool) {
        let selection = self.selection();
        let target = match (extend || selection.is_empty(), forward) {
            (true, _) => self.neighbor(forward),
            (false, true) => selection.end,
            (false, false) => selection.start,
        };
        self.move_to(target, extend);
    }

    pub fn move_to(&mut self, position: usize, extend: bool) {
        self.head = position;
        if !extend {
            self.anchor = position;
        }
    }

    pub fn line(&self) -> Range<usize> {
        let start = self.text[..self.head].rfind('\n').map_or(0, |place| place + 1);
        let end = self.text[self.head..].find('\n').map_or(self.text.len(), |place| self.head + place);
        start..end
    }

    pub fn to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        let count = |end: usize| self.text[..end].encode_utf16().count();
        count(range.start)..count(range.end)
    }

    pub fn from_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.byte_position(range.start)..self.byte_position(range.end)
    }

    fn neighbor(&self, forward: bool) -> usize {
        if forward {
            let next = self.text[self.head..].chars().next();
            self.head + next.map_or(0, char::len_utf8)
        } else {
            let previous = self.text[..self.head].chars().next_back();
            self.head - previous.map_or(0, char::len_utf8)
        }
    }

    fn byte_position(&self, utf16: usize) -> usize {
        let mut units = 0;
        for (index, letter) in self.text.char_indices() {
            if units >= utf16 {
                return index;
            }
            units += letter.len_utf16();
        }
        self.text.len()
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
