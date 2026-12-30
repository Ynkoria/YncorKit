use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    NotADatabase,
    NeedsNewerApp,
    BadSignature,
    Damaged,
    Encryption,
    Problem(String),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotADatabase => "This is not a problem database.",
            Self::NeedsNewerApp => "The database needs a newer version.",
            Self::BadSignature => "The signature is missing or wrong.",
            Self::Damaged => "The database is damaged.",
            Self::Encryption => "Windows could not encrypt or decrypt the database.",
            Self::Problem(detail) => detail,
        })
    }
}

impl std::error::Error for Error {}
