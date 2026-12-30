use crate::{Error, Value};

pub(super) fn number(text: &str) -> Result<Value, Error> {
    let bad = || Error::new(format_args!("`{text}` is not a value"));
    let (sign, digits) = match text.as_bytes().first() {
        Some(b'+') => (1., &text[1..]),
        Some(b'-') => (-1., &text[1..]),
        _ => (1., text),
    };
    match digits {
        "inf" => return Ok(Value::Float(sign * f64::INFINITY)),
        "nan" => return Ok(Value::Float(f64::NAN.copysign(sign))),
        _ => {}
    }
    for (start, base) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        if let Some(digits) = text.strip_prefix(start) {
            let digits = joined(digits, |digit| char::from(digit).is_digit(base)).ok_or_else(bad)?;
            return i64::from_str_radix(&digits, base).map(Value::Integer).map_err(|_| bad());
        }
    }
    let whole_end = digits.find(['.', 'e', 'E']).unwrap_or(digits.len());
    let (whole, rest) = digits.split_at(whole_end);
    let whole = joined(whole, |digit| digit.is_ascii_digit()).ok_or_else(bad)?;
    if whole.len() > 1 && whole.starts_with('0') {
        return Err(bad());
    }
    let minus = if sign < 0. { "-" } else { "" };
    if rest.is_empty() {
        return format!("{minus}{whole}").parse().map(Value::Integer).map_err(|_| bad());
    }
    let (part, power) = rest.split_once(['e', 'E']).map_or((rest, None), |(part, power)| (part, Some(power)));
    let mut clean = format!("{minus}{whole}");
    if let Some(part) = part.strip_prefix('.') {
        clean.push('.');
        clean += &joined(part, |digit| digit.is_ascii_digit()).ok_or_else(bad)?;
    }
    if let Some(power) = power {
        let digits = power.strip_prefix(['+', '-']).unwrap_or(power);
        clean += if power.starts_with('-') { "e-" } else { "e" };
        clean += &joined(digits, |digit| digit.is_ascii_digit()).ok_or_else(bad)?;
    }
    clean.parse().ok().filter(|number: &f64| number.is_finite()).map(Value::Float).ok_or_else(bad)
}

fn joined(digits: &str, fits: impl Fn(u8) -> bool) -> Option<String> {
    let parts = digits.split('_');
    parts.clone().all(|part| !part.is_empty() && part.bytes().all(&fits)).then(|| parts.collect())
}
