use crate::{Angle, Rules, calculate};
use super::alphabet::UNKNOWN;

const OPERATORS: [char; 9] = ['+', '-', '*', '/', '×', '÷', ':', '^', 'x'];

#[derive(Debug, PartialEq)]
pub struct Solved {
    pub sum: String,
    pub value: f64,
}

pub fn solve(lines: &[String], decimal: char) -> Vec<Solved> {
    join(lines).iter().filter_map(|line| solve_line(line, decimal)).collect()
}

pub fn find_number(lines: &[String], decimal: char) -> Option<String> {
    let rules = Rules { angle: Angle::Degrees, decimal };
    let lines = lines.iter().map(|line| clean(line));
    let numbers = lines.flat_map(|line| line.split(' ').map(str::to_owned).collect::<Vec<_>>());
    numbers
        .map(|word| word.trim_matches(|letter: char| !letter.is_ascii_digit() && letter != '-').to_owned())
        .find(|word| word.contains(|letter: char| letter.is_ascii_digit()) && calculate(word, rules).is_some())
}

fn join(lines: &[String]) -> Vec<String> {
    let mut joined: Vec<String> = Vec::new();
    for line in lines {
        let line = clean(line);
        let continues = line.starts_with(['+', '×', '÷', '*', '/', 'x']);
        match joined.last_mut() {
            Some(last) if continues => last.push_str(&line),
            _ => joined.push(line),
        }
    }
    joined
}

fn clean(line: &str) -> String {
    let letters: Vec<char> = line
        .chars()
        .map(|letter| match letter {
            '−' | '–' | '—' => '-',
            'X' => 'x',
            '∙' | '·' | '•' => '×',
            letter => letter,
        })
        .collect();
    let is_digit = |place: Option<usize>| {
        place.and_then(|place| letters.get(place)).is_some_and(char::is_ascii_digit)
    };
    let mut result = String::new();
    for (place, letter) in letters.iter().enumerate() {
        let beside = is_digit(place.checked_sub(1)) || is_digit(Some(place + 1));
        match letter {
            'O' | 'o' if beside => result.push('0'),
            'l' | 'I' | '|' if beside => result.push('1'),
            ' ' if is_group(&letters, place) || is_decimal(&letters, place) => {}
            letter => result.push(*letter),
        }
    }
    result.trim().to_owned()
}

fn is_group(letters: &[char], space: usize) -> bool {
    let before = letters[..space].last().is_some_and(char::is_ascii_digit);
    let after = letters[space + 1..].iter().take_while(|letter| letter.is_ascii_digit()).count();
    before && after == 3
}

fn is_decimal(letters: &[char], space: usize) -> bool {
    matches!(&letters[..space], [.., digit, '.' | ','] if digit.is_ascii_digit())
        && letters.get(space + 1).is_some_and(char::is_ascii_digit)
}

fn solve_line(line: &str, decimal: char) -> Option<Solved> {
    let is_word = |part: &&str| part.contains(|letter: char| letter.is_alphabetic() && letter != 'x');
    let start = line.split_inclusive(' ').take_while(is_word).map(str::len).sum::<usize>();
    let line = &line[start..];
    if line.contains(UNKNOWN) || line.contains("^-") {
        return None;
    }
    let sum = line.split('=').next()?.trim().trim_end_matches(['?', '.', ' ']);
    let start = sum.find(|letter: char| letter.is_ascii_digit() || "(-√".contains(letter))?;
    if sum[..start].ends_with(|letter: char| letter != ' ' && letter != ':') {
        return None;
    }
    let sum = &sum[start..];
    let is_sum = sum.chars().skip(1).any(|letter| OPERATORS.contains(&letter) || letter == '√');
    let is_unknown = sum.contains("x+") || sum.contains("x -") || sum.contains("x +");
    if !(is_sum || sum.starts_with('√')) || is_unknown {
        return None;
    }
    let value = calculate(sum, Rules { angle: Angle::Degrees, decimal })?;
    Some(Solved { sum: sum.to_owned(), value })
}

#[cfg(test)]
mod tests {
    use super::{find_number, solve};

    fn values(lines: &[&str]) -> Vec<f64> {
        let lines: Vec<_> = lines.iter().map(|line| (*line).to_owned()).collect();
        solve(&lines, ',').into_iter().map(|solved| solved.value).collect()
    }

    #[test]
    fn sums_are_found_in_screen_text() {
        assert_eq!(values(&["12 + 5 = ?"]), [17.]);
        assert_eq!(values(&["1 250 x 3"]), [3750.]);
        assert_eq!(values(&["1O × l2 ="]), [120.]);
        assert_eq!(values(&["Soru: 8 ÷ 2"]), [4.]);
        assert_eq!(values(&["15 — 4", "Merhaba", "3*3"]), [11., 9.]);
        assert_eq!(values(&["120", "+ 35"]), [155.]);
    }

    #[test]
    fn a_single_number_is_found() {
        let find = |line: &str| find_number(&[line.to_owned()], ',');
        assert_eq!(find("Toplam: 1 250,50 TL").as_deref(), Some("1250,50"));
        assert_eq!(find("Merhaba"), None);
    }

    #[test]
    fn other_text_is_left_alone() {
        assert!(values(&["Merhaba", "2026", "2x + 3 = 7", "2x+3", "a - b", "", "09:"]).is_empty());
    }
}
