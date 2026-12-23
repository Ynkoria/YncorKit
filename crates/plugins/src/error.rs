#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Unreadable,
    NotAPackage,
    NoKey,
    BadSignature,
    BadContent,
    NeedsNewerApp,
    Older,
}

impl Error {
    pub fn name(self) -> &'static str {
        match self {
            Self::Unreadable => "unreadable",
            Self::NotAPackage => "not_a_package",
            Self::NoKey => "no_key",
            Self::BadSignature => "bad_signature",
            Self::BadContent => "bad_content",
            Self::NeedsNewerApp => "needs_newer_app",
            Self::Older => "older",
        }
    }
}
