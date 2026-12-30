use std::cmp::Ordering;
use std::sync::Arc;

const INSIDE: usize = 22;

#[derive(Clone)]
enum Kept {
    Fixed(&'static str),
    Inside(u8, [u8; INSIDE]),
    Shared(Arc<str>),
}

#[derive(Clone)]
pub struct Text(Kept);

impl Text {
    pub const fn fixed(text: &'static str) -> Self {
        Self(Kept::Fixed(text))
    }

    pub fn as_str(&self) -> &str {
        match &self.0 {
            Kept::Fixed(text) => text,
            Kept::Inside(len, bytes) => unsafe { std::str::from_utf8_unchecked(&bytes[..usize::from(*len)]) },
            Kept::Shared(text) => text,
        }
    }

    fn inside(text: &str) -> Option<Self> {
        let mut bytes = [0; INSIDE];
        bytes.get_mut(..text.len())?.copy_from_slice(text.as_bytes());
        Some(Self(Kept::Inside(text.len() as u8, bytes)))
    }
}

impl From<&str> for Text {
    fn from(text: &str) -> Self {
        Self::inside(text).unwrap_or_else(|| Self(Kept::Shared(text.into())))
    }
}

impl From<String> for Text {
    fn from(text: String) -> Self {
        Self::inside(&text).unwrap_or_else(|| Self(Kept::Shared(text.into())))
    }
}

impl From<Arc<str>> for Text {
    fn from(text: Arc<str>) -> Self {
        Self::inside(&text).unwrap_or(Self(Kept::Shared(text)))
    }
}

impl PartialEq for Text {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for Text {}

impl PartialOrd for Text {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Text {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl From<Text> for Arc<str> {
    fn from(text: Text) -> Self {
        match text.0 {
            Kept::Shared(text) => text,
            _ => text.as_str().into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_length_reads_back() {
        assert_eq!(size_of::<Text>(), 24);
        for len in 0..60 {
            let text: String = "çığ a€😀".chars().cycle().take(len).collect();
            assert_eq!(Text::from(text.as_str()).as_str(), text);
            assert_eq!(Text::from(text.clone()).as_str(), text);
            assert_eq!(&*Arc::<str>::from(Text::from(Arc::<str>::from(text.as_str()))), text);
        }
    }
}
