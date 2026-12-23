use super::functions::{apply, constant, factorial};

const MAX_LENGTH: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Angle {
    Degrees,
    Radians,
}

#[derive(Clone, Copy)]
pub struct Rules {
    pub angle: Angle,
    pub decimal: char,
}

struct Part {
    value: f64,
    is_percent: bool,
}

struct Reader<'a> {
    rest: &'a str,
    rules: Rules,
}

pub fn calculate(text: &str, rules: Rules) -> Option<f64> {
    if text.len() > MAX_LENGTH {
        return None;
    }
    let mut reader = Reader { rest: text, rules };
    let value = reader.sum()?;
    reader.skip_spaces();
    (reader.rest.is_empty() && value.is_finite()).then_some(value)
}

pub fn format_result(value: f64, decimal: &str) -> String {
    let size = value.abs();
    if size != 0. && !(1e-6..1e15).contains(&size) {
        return format!("{value:e}").replace('.', decimal);
    }
    let places = (14 - size.max(1.).log10() as usize).min(10);
    let text = format!("{value:.places$}");
    let text = if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.')
    } else {
        &text
    };
    let text = if text == "-0" { "0" } else { text };
    text.replace('.', decimal)
}

impl Reader<'_> {
    fn skip_spaces(&mut self) {
        self.rest = self.rest.trim_start();
    }

    fn take(&mut self, signs: &[char]) -> Option<char> {
        self.skip_spaces();
        let sign = self.rest.chars().next().filter(|letter| signs.contains(letter))?;
        self.rest = &self.rest[sign.len_utf8()..];
        Some(sign)
    }

    fn sum(&mut self) -> Option<f64> {
        let first = self.product()?;
        let mut total = first.plain();
        while let Some(sign) = self.take(&['+', '-', '−']) {
            let next = self.product()?;
            let value = if next.is_percent { total * next.value / 100. } else { next.value };
            total += if sign == '+' { value } else { -value };
        }
        Some(total)
    }

    fn product(&mut self) -> Option<Part> {
        let mut left = self.signed()?;
        loop {
            let sign = match self.take(&['*', 'x', 'X', '×', '·', '/', ':', '÷']) {
                Some(sign) => sign,
                None if self.continues() => '×',
                None => break,
            };
            let right = self.signed()?.plain();
            let value = if matches!(sign, '/' | ':' | '÷') {
                left.plain() / right
            } else {
                left.plain() * right
            };
            left = Part { value, is_percent: false };
        }
        Some(left)
    }

    fn continues(&mut self) -> bool {
        self.skip_spaces();
        self.rest.starts_with(|letter: char| letter == '(' || letter == '√' || letter.is_alphabetic())
    }

    fn signed(&mut self) -> Option<Part> {
        let mut negative = false;
        while let Some(sign) = self.take(&['-', '−', '+']) {
            negative ^= sign != '+';
        }
        let mut part = self.power()?;
        if negative {
            part.value = -part.value;
        }
        Some(part)
    }

    fn power(&mut self) -> Option<Part> {
        let mut value = self.single()?;
        while self.take(&['!']).is_some() {
            value = factorial(value)?;
        }
        if self.take(&['^']).is_some() {
            value = value.powf(self.signed()?.plain());
        }
        let is_percent = self.take(&['%']).is_some();
        Some(Part { value, is_percent })
    }

    fn single(&mut self) -> Option<f64> {
        if self.take(&['(']).is_some() {
            let value = self.sum()?;
            self.take(&[')'])?;
            return Some(value);
        }
        self.skip_spaces();
        let is_letter = |letter: char| letter.is_alphabetic() && letter != 'x' && letter != 'X';
        if self.rest.starts_with(|letter| letter == '√' || is_letter(letter)) {
            return self.named();
        }
        let is_part = |letter: char| letter.is_ascii_digit() || matches!(letter, '.' | ',');
        let end = self.rest.find(|letter| !is_part(letter)).unwrap_or(self.rest.len());
        let (digits, rest) = self.rest.split_at(end);
        self.rest = rest;
        let number = read_number(digits, self.rules.decimal)?;
        Some(number * self.exponent().unwrap_or(1.))
    }

    fn exponent(&mut self) -> Option<f64> {
        let after = self.rest.strip_prefix(['e', 'E'])?;
        let digits = after.strip_prefix(['-', '+']).unwrap_or(after);
        let length = digits.bytes().take_while(u8::is_ascii_digit).count();
        if length == 0 {
            return None;
        }
        let end = after.len() - digits.len() + length;
        let power: i32 = after[..end].parse().ok()?;
        self.rest = &after[end..];
        Some(10f64.powi(power))
    }

    fn named(&mut self) -> Option<f64> {
        let is_name = |letter: char| letter.is_ascii_alphabetic();
        let end = match self.rest.find(|letter| !is_name(letter)) {
            Some(0) => self.rest.chars().next()?.len_utf8(),
            Some(end) => end,
            None => self.rest.len(),
        };
        let (name, rest) = self.rest.split_at(end);
        self.rest = rest;
        let name = name.to_ascii_lowercase();
        if let Some(value) = constant(&name) {
            return Some(value);
        }
        self.skip_spaces();
        if !self.rest.starts_with('(') && name != "√" {
            return None;
        }
        let value = self.single()?;
        apply(&name, value, self.rules.angle)
    }
}

impl Part {
    fn plain(&self) -> f64 {
        if self.is_percent { self.value / 100. } else { self.value }
    }
}

fn read_number(digits: &str, decimal: char) -> Option<f64> {
    let last = digits.rfind(['.', ',']);
    let Some(last) = last else {
        return digits.parse().ok();
    };
    let mark = &digits[last..=last];
    let has_other = digits[..last].contains(if mark == "." { ',' } else { '.' });
    let is_repeated = digits.matches(mark).count() > 1;
    if is_repeated && has_other {
        return None;
    }
    let plain = |text: &str| text.replace(['.', ','], "");
    let is_group = !has_other
        && !mark.contains(decimal)
        && digits.len() - last == 4
        && !digits.starts_with('0');
    if is_repeated || is_group {
        return plain(digits).parse().ok();
    }
    format!("{}.{}", plain(&digits[..last]), &digits[last + 1..]).parse().ok()
}

#[cfg(test)]
mod tests {
    use super::{Angle, Rules, calculate, format_result};

    const RULES: Rules = Rules { angle: Angle::Degrees, decimal: ',' };

    fn result(text: &str) -> Option<String> {
        calculate(text, RULES).map(|value| format_result(value, ","))
    }

    #[test]
    fn sums_follow_the_usual_order() {
        let expected = [
            ("2+3*4", "14"),
            ("(2+3) x 4", "20"),
            ("10 / 4", "2,5"),
            ("2^3^2", "512"),
            ("-2^2", "-4"),
            ("0,1+0,2", "0,3"),
            ("1.234,5 + 0,5", "1235"),
            ("1,234.5", "1234,5"),
            ("1.000.000 / 2", "500000"),
            ("200 + 10%", "220"),
            ("1.250 x 3", "3750"),
            ("1,250 x 2", "2,5"),
            ("0.125 x 2", "0,25"),
            ("200 x 15%", "30"),
            ("50%", "0,5"),
            ("3 - -2", "5"),
            ("1/3", "0,3333333333"),
        ];
        for (text, wanted) in expected {
            assert_eq!(result(text).as_deref(), Some(wanted), "{text}");
        }
    }

    #[test]
    fn unfinished_and_impossible_sums_have_no_result() {
        for text in ["", "2+", "(2", "2)", "1/0", "abc", "1.2.3,4,5", "2 3", "."] {
            assert_eq!(result(text), None, "{text}");
        }
        assert_eq!(calculate(&"(".repeat(5000), RULES), None);
    }

    #[test]
    fn functions_and_constants_are_known() {
        let expected = [
            ("sin(30)", "0,5"),
            ("cos(90)", "0"),
            ("2sin(90)+1", "3"),
            ("√(16) + sqrt(9)", "7"),
            ("√9^2", "9"),
            ("5!", "120"),
            ("2pi", "6,2831853072"),
            ("ln(e)", "1"),
            ("log(1000)", "3"),
            ("1,5e3", "1500"),
            ("2(3+4)", "14"),
            ("abs(-4)", "4"),
        ];
        for (text, wanted) in expected {
            assert_eq!(result(text).as_deref(), Some(wanted), "{text}");
        }
        for text in ["tan(90)", "sqrt(-1)", "foo(2)", "sin", "1,5!", "2x"] {
            assert_eq!(result(text), None, "{text}");
        }
        let half = calculate("sin(pi/2)", Rules { angle: Angle::Radians, ..RULES });
        assert_eq!(half, Some(1.));
    }
}
