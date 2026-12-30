pub fn reads_right_to_left(text: &str) -> bool {
    let mut inside = 0_usize;
    for letter in text.chars() {
        match letter {
            '\u{2066}'..='\u{2068}' => inside += 1,
            '\u{2069}' => inside = inside.saturating_sub(1),
            _ if inside > 0 => {}
            '\u{200e}' => return false,
            '\u{200f}' | '\u{61c}' => return true,
            _ if letter.is_alphabetic() => return is_right_to_left(letter),
            _ => {}
        }
    }
    false
}

fn is_right_to_left(letter: char) -> bool {
    matches!(letter,
        '\u{590}'..='\u{8ff}'
        | '\u{fb1d}'..='\u{fdff}'
        | '\u{fe70}'..='\u{feff}'
        | '\u{10800}'..='\u{10fff}'
        | '\u{1e800}'..='\u{1efff}')
}

#[cfg(test)]
mod tests {
    use super::reads_right_to_left;

    #[test]
    fn the_first_letter_decides() {
        for text in ["", "123 !", "abc שלום", "12 çığ", "\u{2067}שלום\u{2069} abc", "日本語 שלום"] {
            assert!(!reads_right_to_left(text), "{text}");
        }
        for text in ["שלום abc", "12. مرحبا", "\u{200f}abc", "\u{2066}abc\u{2069} שלום"] {
            assert!(reads_right_to_left(text), "{text}");
        }
    }
}
