use crate::kind::{Kind, is_wide};
use std::str::CharIndices;

#[derive(Clone)]
pub struct LineBreaks<'a> {
    text: &'a str,
    letters: CharIndices<'a>,
    last: Kind,
    is_last_wide: bool,
    has_space: bool,
    is_joined: bool,
    is_first_quote: bool,
    is_hebrew_hyphen: bool,
    is_half_flag: bool,
    is_done: bool,
}

pub fn line_breaks(text: &str) -> LineBreaks<'_> {
    LineBreaks {
        text,
        letters: text.char_indices(),
        last: Kind::Start,
        is_last_wide: false,
        has_space: false,
        is_joined: false,
        is_first_quote: false,
        is_hebrew_hyphen: false,
        is_half_flag: false,
        is_done: false,
    }
}

impl Iterator for LineBreaks<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        while let Some((index, letter)) = self.letters.next() {
            let mut kind = Kind::of(letter);
            let is_joiner = kind == Kind::Joiner;
            if is_joiner || kind == Kind::Mark {
                if self.carries_marks() {
                    self.is_joined = is_joiner;
                    continue;
                }
                kind = Kind::Letter;
            }
            let is_wide = is_wide(letter);
            let breaks = index == 0 || self.breaks_before(kind, is_wide);
            self.accept(kind, is_wide);
            self.is_joined = is_joiner;
            if breaks {
                return Some(index);
            }
        }
        let is_end = !self.is_done;
        self.is_done = true;
        is_end.then_some(self.text.len())
    }
}

impl LineBreaks<'_> {
    fn carries_marks(&self) -> bool {
        !self.has_space && !matches!(self.last, Kind::Start | Kind::Newline | Kind::Return | Kind::ZeroSpace)
    }

    fn accept(&mut self, kind: Kind, is_wide: bool) {
        if kind == Kind::Space {
            self.has_space = true;
            return;
        }
        let before = if self.has_space { Kind::Space } else { self.last };
        self.is_first_quote = kind == Kind::FirstQuote
            && (before.is_quote()
                || matches!(
                    before,
                    Kind::Start
                        | Kind::Newline
                        | Kind::Return
                        | Kind::Opening
                        | Kind::Glue
                        | Kind::Space
                        | Kind::ZeroSpace
                ));
        self.is_hebrew_hyphen = matches!(kind, Kind::Hyphen | Kind::HardHyphen | Kind::After) && before == Kind::Hebrew;
        self.is_half_flag = kind == Kind::Flag && !(self.is_half_flag && before == Kind::Flag);
        (self.last, self.is_last_wide, self.has_space) = (kind, is_wide, false);
    }

    fn breaks_before(&self, kind: Kind, is_wide: bool) -> bool {
        match self.last {
            Kind::Newline if !self.has_space => return true,
            Kind::Return if !self.has_space => return kind != Kind::Newline,
            _ => {}
        }
        match kind {
            Kind::Newline | Kind::Return | Kind::Space | Kind::ZeroSpace => false,
            _ if self.last == Kind::ZeroSpace => true,
            _ if self.is_joined => false,
            Kind::Closing | Kind::Bracket | Kind::Exclamation | Kind::Slash | Kind::Separator | Kind::WordJoiner => false,
            _ if self.last == Kind::Opening || self.is_first_quote => false,
            _ if self.has_space => self.breaks_after_space(kind),
            _ => self.breaks_between(kind, is_wide),
        }
    }

    fn breaks_after_space(&self, kind: Kind) -> bool {
        match (self.last, kind) {
            (Kind::Closing | Kind::Bracket, Kind::NonStarter) | (Kind::Both, Kind::Both) => false,
            (_, Kind::LastQuote) => !self.ends_a_quote(),
            _ => true,
        }
    }

    fn ends_a_quote(&self) -> bool {
        let mut kinds = self.letters.clone().map(|(_, letter)| Kind::of(letter));
        kinds.find(|kind| !matches!(kind, Kind::Mark | Kind::Joiner)).is_none_or(|next| {
            next.is_quote()
                || matches!(
                    next,
                    Kind::Space
                        | Kind::Glue
                        | Kind::WordJoiner
                        | Kind::Closing
                        | Kind::Bracket
                        | Kind::Exclamation
                        | Kind::Separator
                        | Kind::Slash
                        | Kind::Newline
                        | Kind::Return
                        | Kind::ZeroSpace
                )
        })
    }

    fn breaks_between(&self, kind: Kind, is_wide: bool) -> bool {
        let last = self.last;
        match kind {
            _ if matches!(last, Kind::WordJoiner | Kind::Glue) => false,
            Kind::Glue => matches!(last, Kind::After | Kind::Hyphen | Kind::HardHyphen),
            _ if kind.is_quote() || last.is_quote() => false,
            _ if last == Kind::Object || kind == Kind::Object => true,
            Kind::After | Kind::Hyphen | Kind::HardHyphen | Kind::NonStarter | Kind::Dots => false,
            _ if last == Kind::Before || self.is_hebrew_hyphen => false,
            _ => !self.is_one_part(kind, is_wide),
        }
    }

    fn is_one_part(&self, kind: Kind, is_wide: bool) -> bool {
        let last = self.last;
        let is_picture = |kind: Kind| kind.is_syllable() || matches!(kind, Kind::Ideograph | Kind::Person | Kind::Skin);
        let is_word = |kind: Kind| kind.is_letter() || kind == Kind::Number;
        match (last, kind) {
            (Kind::Both, Kind::Both) | (Kind::Slash, Kind::Hebrew) | (Kind::Person, Kind::Skin) => true,
            (Kind::Flag, Kind::Flag) => self.is_half_flag,
            (Kind::First, Kind::First | Kind::Middle | Kind::Open | Kind::Closed)
            | (Kind::Middle | Kind::Open, Kind::Middle | Kind::Last)
            | (Kind::Last | Kind::Closed, Kind::Last) => true,
            (Kind::Prefix | Kind::Postfix, Kind::Opening | Kind::Number) => true,
            (Kind::Closing | Kind::Bracket | Kind::Number, Kind::Prefix | Kind::Postfix) => true,
            (Kind::Hyphen | Kind::Separator | Kind::Slash, Kind::Number) => true,
            (Kind::Prefix, _) if is_picture(kind) => true,
            (_, Kind::Postfix) if is_picture(last) => true,
            (_, Kind::Prefix | Kind::Postfix) => last.is_letter(),
            (Kind::Prefix | Kind::Postfix | Kind::Separator, _) if kind.is_letter() => true,
            (_, Kind::Opening) => is_word(last) && !is_wide,
            (Kind::Bracket, _) => is_word(kind) && !self.is_last_wide,
            _ => is_word(last) && is_word(kind),
        }
    }
}
