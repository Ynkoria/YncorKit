pub(super) struct Tag<'a> {
    pub name: &'a str,
    pub values: Vec<(&'a str, &'a str)>,
    pub is_empty: bool,
    pub closes: bool,
}

impl<'a> Tag<'a> {
    pub fn value(&self, name: &str) -> Option<&'a str> {
        self.values.iter().find(|(known, _)| *known == name).map(|(_, value)| value.trim())
    }
}

pub(super) fn tags(text: &str) -> impl Iterator<Item = Tag<'_>> {
    let mut rest = text;
    std::iter::from_fn(move || {
        loop {
            rest = &rest[rest.find('<')? + 1..];
            let skipped = [("!--", "-->"), ("![CDATA[", "]]>"), ("?", "?>"), ("!", ">")];
            if let Some((_, end)) = skipped.iter().find(|(start, _)| rest.starts_with(start)) {
                rest = &rest[rest.find(end)? + end.len()..];
                continue;
            }
            let end = end_of(rest)?;
            let tag = read(&rest[..end]);
            rest = &rest[end + 1..];
            return Some(tag);
        }
    })
}

fn end_of(text: &str) -> Option<usize> {
    let mut quote = None;
    text.bytes().position(|letter| {
        match quote {
            Some(open) if open == letter => quote = None,
            None if letter == b'"' || letter == b'\'' => quote = Some(letter),
            None => return letter == b'>',
            Some(_) => {}
        }
        false
    })
}

fn read(text: &str) -> Tag<'_> {
    let closes = text.starts_with('/');
    let text = text.trim_start_matches('/').trim_end();
    let is_empty = text.ends_with('/');
    let text = text.trim_end_matches('/');
    let (name, mut rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    let mut values = Vec::new();
    while let Some((name, after)) = rest.split_once('=') {
        let after = after.trim_start();
        let Some(quote) = after.chars().next().filter(|quote| matches!(quote, '"' | '\'')) else {
            break;
        };
        let Some((value, next)) = after[1..].split_once(quote) else {
            break;
        };
        values.push((name.trim(), value));
        rest = next;
    }
    let name = name.rsplit(':').next().unwrap_or(name);
    Tag { name, values, is_empty, closes }
}
