use super::Translation;

const KILOBYTE: u64 = 1024;
const MEGABYTE: f64 = 1024. * 1024.;

pub fn format_number(translation: &Translation, value: f64) -> String {
    let text = if value >= 100. {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    };
    text.replace('.', &translation.get("number.decimal"))
}

pub fn format_size(translation: &Translation, bytes: u64) -> String {
    let megabytes = bytes as f64 / MEGABYTE;
    if megabytes < 0.1 {
        return format!("{} KB", bytes.div_ceil(KILOBYTE));
    }
    if megabytes >= 1024. {
        format!("{} GB", format_number(translation, megabytes / 1024.))
    } else {
        format!("{} MB", format_number(translation, megabytes))
    }
}

pub fn format_count(translation: &Translation, count: usize) -> String {
    let digits = count.to_string();
    let separator = translation.get("number.group");
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push_str(&separator);
        }
        text.push(digit);
    }
    text
}
