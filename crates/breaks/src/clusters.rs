use crate::marks::{JOINER, is_flag, is_mark, is_picture};

const LINKED: [std::ops::RangeInclusive<char>; 6] = [
    '\u{900}'..='\u{97f}',
    '\u{980}'..='\u{9ff}',
    '\u{a80}'..='\u{aff}',
    '\u{b00}'..='\u{b7f}',
    '\u{c00}'..='\u{c7f}',
    '\u{d00}'..='\u{d7f}',
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Control,
    Mark,
    First,
    Middle,
    Open,
    Closed,
    Last,
    Before,
    Other,
}

#[derive(Clone)]
pub struct Clusters<'a> {
    text: &'a str,
    start: usize,
}

pub fn clusters(text: &str) -> Clusters<'_> {
    Clusters { text, start: 0 }
}

fn part(letter: char) -> Part {
    match letter {
        ' '..='~' | '\u{a0}'..='\u{ac}' | '\u{ae}'..='\u{2ff}' => Part::Other,
        '\0'..='\u{1f}' | '\u{7f}'..='\u{9f}' | '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}' | '\u{200e}'
        | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff0}'..='\u{fffb}' => {
            Part::Control
        }
        JOINER => Part::Mark,
        '\u{1100}'..='\u{115f}' | '\u{a960}'..='\u{a97c}' => Part::First,
        '\u{1160}'..='\u{11a7}' | '\u{d7b0}'..='\u{d7c6}' => Part::Middle,
        '\u{11a8}'..='\u{11ff}' | '\u{d7cb}'..='\u{d7fb}' => Part::Last,
        '가'..='힣' if (u32::from(letter) - 0xac00).is_multiple_of(28) => Part::Open,
        '가'..='힣' => Part::Closed,
        '\u{600}'..='\u{605}' | '\u{6dd}' | '\u{70f}' | '\u{890}'..='\u{891}' | '\u{8e2}' | '\u{d4e}' => Part::Before,
        _ if is_mark(letter) => Part::Mark,
        _ => Part::Other,
    }
}

fn is_link(letter: char) -> bool {
    matches!(letter, '\u{94d}' | '\u{9cd}' | '\u{acd}' | '\u{b4d}' | '\u{c4d}' | '\u{d4d}')
}

fn is_base(letter: char) -> bool {
    let place = u32::from(letter) & 0x7f;
    LINKED.iter().any(|script| script.contains(&letter)) && matches!(place, 0x15..=0x39 | 0x58..=0x5f | 0x78..=0x7f)
}

fn first_length(text: &str) -> usize {
    if let [first, second, ..] = *text.as_bytes()
        && first.is_ascii()
        && second.is_ascii()
    {
        return if (first, second) == (b'\r', b'\n') { 2 } else { 1 };
    }
    let mut letters = text.char_indices();
    let Some((_, mut last)) = letters.next() else {
        return 0;
    };
    let mut last_part = part(last);
    let mut has_picture = is_picture(last);
    let mut has_link = is_link(last);
    let mut is_half_flag = is_flag(last);
    for (index, letter) in letters {
        let next = part(letter);
        let joins = match (last_part, next) {
            (Part::Control, _) | (_, Part::Control) => false,
            (Part::First, Part::First | Part::Middle | Part::Open | Part::Closed)
            | (Part::Middle | Part::Open, Part::Middle | Part::Last)
            | (Part::Closed | Part::Last, Part::Last)
            | (Part::Before, _)
            | (_, Part::Mark) => true,
            _ => {
                (last == JOINER && has_picture && is_picture(letter))
                    || (has_link && is_base(letter))
                    || (is_half_flag && is_flag(letter))
            }
        };
        if !joins {
            return index;
        }
        if next != Part::Mark {
            has_picture = is_picture(letter);
            has_link = false;
        }
        has_link |= is_link(letter);
        is_half_flag = last_part == Part::Before && is_flag(letter);
        (last, last_part) = (letter, next);
    }
    text.len()
}

impl<'a> Iterator for Clusters<'a> {
    type Item = (usize, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        let length = first_length(self.text);
        if length == 0 {
            return None;
        }
        let (cluster, rest) = self.text.split_at(length);
        let start = self.start;
        (self.text, self.start) = (rest, start + length);
        Some((start, cluster))
    }
}
