mod encode;
mod train;
mod words;

pub use encode::Encoder;
pub use words::Words;

const MAX_WORDS: usize = 224 + 32 * 256;
const MAX_WORD_LENGTH: usize = 64;

fn short_codes(count: usize) -> usize {
    let pages = count.saturating_sub(256).div_ceil(255);
    256 - pages
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(texts: &[&str]) {
        let encoder = Encoder::new(texts);
        let words = Words::new(encoder.table()).unwrap_or_default();
        for text in texts {
            assert_eq!(words.decode(&encoder.encode(text)).as_deref(), Some(*text));
        }
    }

    #[test]
    fn texts_survive() {
        check(&[]);
        check(&["", "a", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "İnternet bağlantısı yok", "更新できません"]);
    }

    #[test]
    fn many_words_need_two_byte_codes() {
        let texts: Vec<_> = (0..6000).map(|no| format!("kayıt {} numara {}", no * 7919 % 6007, no)).collect();
        let texts: Vec<_> = texts.iter().map(String::as_str).collect();
        check(&texts);
        let size: usize = texts.iter().map(|text| text.len()).sum();
        let encoder = Encoder::new(&texts);
        let packed: usize = texts.iter().map(|text| encoder.encode(text).len()).sum();
        assert!(packed * 2 < size, "{packed} {size}");
    }

    #[test]
    fn every_code_fits() {
        for count in 0..=MAX_WORDS {
            let short = short_codes(count);
            assert!(short + (256 - short) * 256 >= count);
        }
    }

    #[test]
    fn damaged_data_is_refused() {
        let encoder = Encoder::new(&["bir iki üç"]);
        let words = Words::new(encoder.table()).unwrap_or_default();
        assert_eq!(words.decode(&[255, 255, 255]), None);
        assert!(Words::new(vec![9, 0, 0, 0, 1]).is_none());
    }
}
