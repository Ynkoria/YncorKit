pub(super) struct Numbers<'a> {
    rest: &'a str,
}

impl<'a> Numbers<'a> {
    pub fn new(rest: &'a str) -> Self {
        Self { rest }
    }

    pub fn letter(&mut self) -> Option<char> {
        self.skip();
        let letter = self.rest.chars().next().filter(char::is_ascii_alphabetic)?;
        self.rest = &self.rest[1..];
        Some(letter)
    }

    pub fn number(&mut self) -> Option<f32> {
        self.skip();
        let bytes = self.rest.as_bytes();
        let digits = |from: usize| from + bytes[from..].iter().take_while(|digit| digit.is_ascii_digit()).count();
        let sign = |from: usize| from + usize::from(matches!(bytes.get(from), Some(b'+' | b'-')));
        let mut end = digits(sign(0));
        if bytes.get(end) == Some(&b'.') {
            end = digits(end + 1);
        }
        if matches!(bytes.get(end), Some(b'e' | b'E')) {
            let power = sign(end + 1);
            let after = digits(power);
            if after > power {
                end = after;
            }
        }
        let number = self.rest[..end].parse().ok().filter(|number: &f32| number.is_finite())?;
        self.rest = &self.rest[end..];
        Some(number)
    }

    pub fn flag(&mut self) -> Option<bool> {
        self.skip();
        let flag = match self.rest.as_bytes().first()? {
            b'0' => false,
            b'1' => true,
            _ => return None,
        };
        self.rest = &self.rest[1..];
        Some(flag)
    }

    fn skip(&mut self) {
        self.rest = self.rest.trim_start_matches(|letter: char| letter == ',' || letter.is_ascii_whitespace());
    }
}

pub(super) fn numbers(text: &str) -> Vec<f32> {
    let mut numbers = Numbers::new(text);
    std::iter::from_fn(|| numbers.number()).collect()
}
