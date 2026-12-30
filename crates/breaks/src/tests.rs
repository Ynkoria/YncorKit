use super::*;

fn lines(text: &str) -> String {
    let breaks: Vec<usize> = line_breaks(text).collect();
    let mut shown = String::new();
    for (index, letter) in text.char_indices() {
        if index > 0 && breaks.contains(&index) {
            shown.push('|');
        }
        shown.push(letter);
    }
    shown
}

fn parts(text: &str) -> Vec<&str> {
    clusters(text).map(|(_, part)| part).collect()
}

#[test]
fn lines_break_between_words() {
    let wanted = [
        "Görev |çubuğu, |%50 |(yarım) |açık.",
        "« Annuler |l'action » |est |là : |3,5 |€",
        "a-|b |-1 |1/2 |c/|d |e–|f |g…",
        "タ|ス|ク|バー|を|表|示|し|ま|す。|「は|い」|を|選|ぶ",
        "작|업 |표|시|줄|(기|본)",
        "Дата: |12.05.2026 |№5",
        "👩\u{200d}💻|👍🏽|🇹🇷|🇩🇪",
        "x\u{a0}y|\t|z",
        "a\n|b\r\n|c",
        "$5 |5% |a\u{301}b |«c» |“d”",
    ];
    for line in wanted {
        let line = line.replace("|\t|", "\t|");
        assert_eq!(lines(&line.replace('|', "")), line);
    }
    assert_eq!(line_breaks("ab").collect::<Vec<_>>(), [0, 2]);
}

#[test]
fn one_shown_letter_stays_whole() {
    assert_eq!(parts("ae\u{301}\r\n\n"), ["a", "e\u{301}", "\r\n", "\n"]);
    assert_eq!(parts("👩\u{200d}💻👍🏽🇹🇷🇩🇪❤\u{fe0f}"), ["👩\u{200d}💻", "👍🏽", "🇹🇷", "🇩🇪", "❤\u{fe0f}"]);
    assert_eq!(parts("한\u{1112}\u{1161}\u{11ab}글"), ["한", "\u{1112}\u{1161}\u{11ab}", "글"]);
    assert_eq!(parts("क\u{94d}षि"), ["क\u{94d}षि"]);
    assert_eq!(parts("กำ"), ["กำ"]);
    assert!(parts("").is_empty());
    let text = "Aé字👩\u{200d}💻\u{301}";
    assert_eq!(clusters(text).map(|(start, part)| &text[start..start + part.len()]).collect::<String>(), text);
}
