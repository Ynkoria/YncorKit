use crate::{Rules, calculate};

const BASE: &str = "EUR";
const SIGNS: [(char, &str); 4] = [('$', "USD"), ('€', "EUR"), ('£', "GBP"), ('₺', "TRY")];

#[derive(Clone, Debug, PartialEq)]
pub struct Rates {
    pub date: String,
    rates: Vec<(String, f64)>,
}

impl Rates {
    pub fn read(content: &str) -> Option<Self> {
        let date = value(content, "time=")?;
        let mut rates = vec![(BASE.to_owned(), 1.)];
        for part in content.split("currency=").skip(1) {
            let code = part.get(1..4).filter(|code| code.bytes().all(|it| it.is_ascii_uppercase()));
            let rate = value(part, "rate=").and_then(|rate| rate.parse::<f64>().ok());
            rates.extend(code.map(str::to_owned).zip(rate.filter(|rate| rate.is_normal() && *rate > 0.)));
        }
        let is_date = date.len() == 10 && date.bytes().all(|it| it.is_ascii_digit() || it == b'-');
        (is_date && rates.len() > 1).then(|| Self { date: date.to_owned(), rates })
    }

    pub fn codes(&self) -> impl Iterator<Item = &str> {
        self.rates.iter().map(|(code, _)| code.as_str())
    }

    pub fn rate(&self, from: &str, to: &str) -> Option<f64> {
        let find = |wanted| self.rates.iter().find(|(code, _)| code == wanted).map(|(_, rate)| rate);
        Some(find(to)? / find(from)?)
    }

    pub fn calculate(&self, text: &str, from: &str, to: &str, rules: Rules) -> Option<f64> {
        let mut sum = String::new();
        let mut rest = text;
        let mut has_code = false;
        while let Some(letter) = rest.chars().next() {
            let Some((code, length)) = self.code_at(rest) else {
                sum.push(letter);
                rest = &rest[letter.len_utf8()..];
                continue;
            };
            rest = &rest[length..];
            has_code = true;
            if !sum.trim_end().ends_with(|letter: char| letter.is_ascii_digit() || letter == ')') {
                let end = rest.find(|letter: char| !(letter.is_ascii_digit() || " .,".contains(letter)));
                let (amount, after) = rest.split_at(end.unwrap_or(rest.len()));
                sum.push_str(amount.trim());
                rest = after;
            }
            let is_converted = rest.trim_start().starts_with(['×', 'x', 'X', '*']);
            if !is_converted {
                let rate = self.rate(code, to)?;
                sum.push_str(&format!("×({rate:.12})").replace('.', &rules.decimal.to_string()));
            }
            sum.push(' ');
        }
        let value = calculate(&sum, rules)?;
        Some(if has_code { value } else { value * self.rate(from, to)? })
    }

    fn code_at(&self, text: &str) -> Option<(&str, usize)> {
        let sign = text.chars().next()?;
        if let Some((_, code)) = SIGNS.iter().find(|(known, _)| *known == sign) {
            return Some((code, sign.len_utf8()));
        }
        let wanted = text.get(..3)?;
        if text[3..].starts_with(char::is_alphanumeric) {
            return None;
        }
        self.codes().find(|code| code.eq_ignore_ascii_case(wanted)).map(|code| (code, 3))
    }
}

fn value<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let (_, rest) = text.split_once(name)?;
    let quote = rest.chars().next().filter(|letter| matches!(letter, '\'' | '"'))?;
    rest[1..].split(quote).next()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Angle;

    const PAGE: &str = "<Cube time='2026-12-22'><Cube currency='USD' rate='1.25'/>\
        <Cube currency=\"TRY\" rate=\"50\"/><Cube currency='BAD' rate='0'/></Cube>";

    #[test]
    fn rates_are_read_and_crossed() {
        let rates = Rates::read(PAGE);
        assert_eq!(rates.as_ref().map(|rates| rates.date.as_str()), Some("2026-12-22"));
        assert_eq!(rates.as_ref().map(|rates| rates.codes().count()), Some(3));
        assert_eq!(rates.and_then(|rates| rates.rate("USD", "TRY")), Some(40.));
        assert_eq!(Rates::read("<html>404</html>"), None);
        assert_eq!(Rates::read("time='yesterday' currency='USD' rate='1'"), None);
    }

    #[test]
    fn amounts_in_different_currencies_are_added() {
        let rules = Rules { angle: Angle::Degrees, decimal: ',' };
        let sum = |text| {
            let value = Rates::read(PAGE)?.calculate(text, "USD", "TRY", rules)?;
            Some((value * 1e4).round() / 1e4)
        };
        assert_eq!(sum("10"), Some(400.));
        assert_eq!(sum("10 usd + 2,5 EUR"), Some(525.));
        assert_eq!(sum("$10 + €2 - 5₺"), Some(495.));
        assert_eq!(sum("450 USD × 36,42 + 250 EUR × 38,15"), Some(25926.5));
        assert_eq!(sum("10 USD +"), None);
    }
}
