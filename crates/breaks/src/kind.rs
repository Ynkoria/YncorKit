use crate::marks::{JOINER, is_flag, is_mark};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Start,
    Newline,
    Return,
    Space,
    ZeroSpace,
    Joiner,
    Mark,
    WordJoiner,
    Glue,
    Letter,
    Hebrew,
    Number,
    Ideograph,
    First,
    Middle,
    Last,
    Open,
    Closed,
    Opening,
    Closing,
    Bracket,
    Quote,
    FirstQuote,
    LastQuote,
    Exclamation,
    Separator,
    Slash,
    Prefix,
    Postfix,
    Hyphen,
    HardHyphen,
    After,
    Before,
    Both,
    NonStarter,
    Dots,
    Object,
    Flag,
    Person,
    Skin,
}

impl Kind {
    pub fn of(letter: char) -> Self {
        if letter.is_ascii() { Self::of_plain(letter) } else { Self::of_other(letter) }
    }

    pub fn is_syllable(self) -> bool {
        matches!(self, Self::First | Self::Middle | Self::Last | Self::Open | Self::Closed)
    }

    pub fn is_letter(self) -> bool {
        matches!(self, Self::Letter | Self::Hebrew)
    }

    pub fn is_quote(self) -> bool {
        matches!(self, Self::Quote | Self::FirstQuote | Self::LastQuote)
    }

    fn of_plain(letter: char) -> Self {
        match letter {
            '\n' | '\u{b}' | '\u{c}' => Self::Newline,
            '\r' => Self::Return,
            '\t' | '|' => Self::After,
            ' ' => Self::Space,
            '!' | '?' => Self::Exclamation,
            '"' | '\'' => Self::Quote,
            '$' | '+' | '\\' => Self::Prefix,
            '%' => Self::Postfix,
            '(' | '[' | '{' => Self::Opening,
            ')' | ']' => Self::Bracket,
            '}' => Self::Closing,
            ',' | '.' | ':' | ';' => Self::Separator,
            '-' => Self::Hyphen,
            '/' => Self::Slash,
            '0'..='9' => Self::Number,
            _ if letter.is_ascii_control() => Self::Mark,
            _ => Self::Letter,
        }
    }

    fn of_other(letter: char) -> Self {
        match letter {
            '\u{c0}'..='\u{2c7}' | '\u{386}'..='\u{482}' | '\u{48a}'..='\u{556}' | '\u{620}'..='\u{64a}' => {
                Self::Letter
            }
            '\u{4e00}'..='\u{9fff}' | '\u{3400}'..='\u{4dbf}' => Self::Ideograph,
            '가'..='힣' if (u32::from(letter) - 0xac00).is_multiple_of(28) => Self::Open,
            '가'..='힣' => Self::Closed,
            '\u{85}' | '\u{2028}' | '\u{2029}' => Self::Newline,
            '\u{200b}' => Self::ZeroSpace,
            JOINER => Self::Joiner,
            '\u{2060}' | '\u{feff}' => Self::WordJoiner,
            '\u{a0}' | '\u{202f}' | '\u{2007}' | '\u{2011}' | '\u{34f}' | '\u{35c}'..='\u{362}' => Self::Glue,
            '\u{80}'..='\u{9f}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{206f}' => {
                Self::Mark
            }
            '«' | '‘' | '‛' | '“' | '‟' | '‹' => Self::FirstQuote,
            '»' | '’' | '”' | '›' => Self::LastQuote,
            '¡' | '¿' | '‚' | '„' | '〈' | '《' | '「' | '『' | '【' | '〔' | '〖' | '〘' | '〚' | '〝' | '（' | '［'
            | '｛' | '｟' | '｢' | '⁅' | '⁽' | '₍' | '⟦' | '⟨' | '⟪' | '⟬' | '⟮' | '⌈' | '⌊' => Self::Opening,
            '、' | '。' | '〉' | '》' | '」' | '』' | '】' | '〕' | '〗' | '〙' | '〛' | '〞' | '〟' | '）' | '］' | '｝'
            | '｠' | '｡' | '｣' | '､' | '，' | '．' | '⁆' | '⁾' | '₎' | '⟧' | '⟩' | '⟫' | '⟭' | '⟯' | '⌉' | '⌋' => {
                Self::Closing
            }
            '！' | '？' | '❣' | '\u{61b}' | '\u{61e}' | '؟' | '۔' => Self::Exclamation,
            '\u{37e}' | '։' | '،' | '؍' | '⁄' => Self::Separator,
            '£' | '¤' | '¥' | '±' | '№' | '−' | '∓' | '＄' | '￡' | '￥' | '￦' | '\u{20a0}'..='\u{20cf}' => {
                if matches!(letter, '₧' | '₶' | '₻' | '₾' | '\u{20c0}') { Self::Postfix } else { Self::Prefix }
            }
            '¢' | '°' | '‰'..='‷' | '⁗' | '℃' | '℉' | '％' | '￠' | '٪' | '؋' | '﷼' => Self::Postfix,
            '‐' => Self::HardHyphen,
            '\u{ad}' | '–' | '‒' | '‧' | '⁖' | '⁘'..='⁛' | '⁝' | '⁞' | '\u{3000}' | '\u{1680}'
            | '\u{2000}'..='\u{2006}' | '\u{2008}'..='\u{200a}' | '\u{205f}' | '।' | '॥' | '་' => Self::After,
            '´' | 'ˈ' | 'ˌ' | '˟' => Self::Before,
            '—' | '⸺' | '⸻' => Self::Both,
            '․'..='…' | '⋯' | '︙' => Self::Dots,
            '\u{fffc}' => Self::Object,
            '‼' | '‽' | '⁇'..='⁉' | '々' | '〜' | '〻' | '〼' | '゛'..='ゞ' | '゠' | '・'..='ヾ' | 'ぁ' | 'ぃ' | 'ぅ' | 'ぇ'
            | 'ぉ' | 'っ' | 'ゃ' | 'ゅ' | 'ょ' | 'ゎ' | 'ゕ' | 'ゖ' | 'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ' | 'ッ' | 'ャ' | 'ュ'
            | 'ョ' | 'ヮ' | 'ヵ' | 'ヶ' | 'ㇰ'..='ㇿ' | '：' | '；' | '･' | 'ｧ'..='ｰ' | 'ﾞ' | 'ﾟ' => Self::NonStarter,
            '\u{1100}'..='\u{115f}' | '\u{a960}'..='\u{a97c}' => Self::First,
            '\u{1160}'..='\u{11a7}' | '\u{d7b0}'..='\u{d7c6}' => Self::Middle,
            '\u{11a8}'..='\u{11ff}' | '\u{d7cb}'..='\u{d7fb}' => Self::Last,
            '\u{5d0}'..='\u{5f2}' | '\u{fb1d}' | '\u{fb1f}'..='\u{fb4f}' => Self::Hebrew,
            _ if is_flag(letter) => Self::Flag,
            _ if is_person(letter) => Self::Person,
            '\u{1f3fb}'..='\u{1f3ff}' => Self::Skin,
            _ if is_mark(letter) => Self::Mark,
            _ if is_digit(letter) => Self::Number,
            _ if is_ideograph(letter) => Self::Ideograph,
            _ => Self::Letter,
        }
    }
}

pub(crate) fn is_wide(letter: char) -> bool {
    letter >= '\u{1100}' && matches!(
        letter,
        '\u{1100}'..='\u{115f}' | '\u{2e80}'..='\u{303e}' | '\u{3041}'..='\u{a4cf}' | '\u{a960}'..='\u{a97c}'
            | '\u{ac00}'..='\u{d7a3}' | '\u{f900}'..='\u{faff}' | '\u{fe10}'..='\u{fe19}' | '\u{fe30}'..='\u{fe6b}'
            | '\u{ff01}'..='\u{ffdc}' | '\u{ffe0}'..='\u{ffee}' | '₩' | '\u{1f200}'..='\u{1f64f}' | '\u{1f680}'..='\u{1f6ff}'
            | '\u{1f900}'..='\u{1faff}' | '\u{20000}'..='\u{3fffd}'
    )
}

fn is_digit(letter: char) -> bool {
    let scripts = [
        0x660, 0x6f0, 0x7c0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xbe6, 0xc66, 0xce6, 0xd66, 0xde6, 0xe50, 0xed0, 0xf20,
        0x1040, 0x17e0, 0x1810, 0x1d7ce,
    ];
    let code = u32::from(letter);
    matches!(letter, '٫' | '٬') || scripts.iter().any(|start| (*start..start + 10).contains(&code))
}

fn is_ideograph(letter: char) -> bool {
    matches!(
        letter,
        '⌚' | '⌛' | '⏰'..='⏳' | '☀'..='☃' | '☔' | '☕' | '☘' | '☚'..='☟' | '☹'..='☻' | '♨' | '♿' | '⚽'..='⛈'
            | '⛍' | '⛏'..='⛑' | '⛓' | '⛔' | '⛪' | '⛱'..='⛵' | '⛷'..='⛺' | '⛽'..='✄' | '✈' | '✉' | '❤'
            | '\u{2e80}'..='\u{3001}' | '\u{3003}'..='\u{4dbf}' | '\u{4e00}'..='\u{a4cf}' | '\u{f900}'..='\u{faff}'
            | '\u{fe30}'..='\u{fe6b}' | '\u{ff01}'..='\u{ff9d}' | '\u{ffe2}'..='\u{ffe4}'
            | '\u{1f000}'..='\u{1f0ff}' | '\u{1f200}'..='\u{1f64f}' | '\u{1f680}'..='\u{1f6ff}'
            | '\u{1f900}'..='\u{1faff}' | '\u{20000}'..='\u{3fffd}'
    )
}

fn is_person(letter: char) -> bool {
    matches!(
        letter,
        '☝' | '⛹' | '✊'..='✍' | '\u{1f385}' | '\u{1f3c2}'..='\u{1f3c4}' | '\u{1f3c7}' | '\u{1f3ca}'..='\u{1f3cc}'
            | '\u{1f442}'..='\u{1f443}' | '\u{1f446}'..='\u{1f450}' | '\u{1f466}'..='\u{1f478}' | '\u{1f47c}'
            | '\u{1f481}'..='\u{1f483}' | '\u{1f485}'..='\u{1f487}' | '\u{1f48f}' | '\u{1f491}' | '\u{1f4aa}'
            | '\u{1f574}'..='\u{1f575}' | '\u{1f57a}' | '\u{1f590}' | '\u{1f595}'..='\u{1f596}'
            | '\u{1f645}'..='\u{1f647}' | '\u{1f64b}'..='\u{1f64f}' | '\u{1f6a3}' | '\u{1f6b4}'..='\u{1f6b6}'
            | '\u{1f6c0}' | '\u{1f6cc}' | '\u{1f90c}' | '\u{1f90f}' | '\u{1f918}'..='\u{1f91f}' | '\u{1f926}'
            | '\u{1f930}'..='\u{1f939}' | '\u{1f93c}'..='\u{1f93e}' | '\u{1f977}' | '\u{1f9b5}'..='\u{1f9b6}'
            | '\u{1f9b8}'..='\u{1f9b9}' | '\u{1f9bb}' | '\u{1f9cd}'..='\u{1f9cf}' | '\u{1f9d1}'..='\u{1f9dd}'
            | '\u{1fac3}'..='\u{1fac5}' | '\u{1faf0}'..='\u{1faf8}'
    )
}
