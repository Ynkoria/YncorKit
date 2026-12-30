pub use crate::{bail, ensure, fault};

use std::error::Error as Cause;
use std::fmt::{self, Debug, Display, Formatter};

pub type Result<T, E = Error> = std::result::Result<T, E>;

type Origin = Box<dyn Cause + Send + Sync>;

enum Layer {
    Words(String),
    Origin(Origin),
}

pub struct Error {
    top: Layer,
    below: Option<Box<Error>>,
}

impl Error {
    pub fn new(cause: impl Cause + Send + Sync + 'static) -> Self {
        Self { top: Layer::Origin(Box::new(cause)), below: None }
    }

    pub fn msg(words: impl Display) -> Self {
        Self { top: Layer::Words(words.to_string()), below: None }
    }

    pub fn context(self, words: impl Display) -> Self {
        Self { top: Layer::Words(words.to_string()), below: Some(Box::new(self)) }
    }

    pub fn downcast_ref<E: Cause + 'static>(&self) -> Option<&E> {
        let here = match &self.top {
            Layer::Origin(cause) => cause.downcast_ref(),
            Layer::Words(_) => None,
        };
        here.or_else(|| self.below.as_ref()?.downcast_ref())
    }

    fn reasons(&self) -> Vec<String> {
        let mut reasons = vec![self.top.to_string()];
        if let Layer::Origin(cause) = &self.top {
            let mut next = cause.source();
            while let Some(cause) = next {
                reasons.push(cause.to_string());
                next = cause.source();
            }
        }
        if let Some(below) = &self.below {
            reasons.extend(below.reasons());
        }
        reasons
    }
}

impl Display for Layer {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Words(words) => f.write_str(words),
            Self::Origin(cause) => Display::fmt(cause, f),
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if f.alternate() { f.write_str(&self.reasons().join(": ")) } else { Display::fmt(&self.top, f) }
    }
}

impl Debug for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.reasons().join("\n  "))
    }
}

impl<E: Cause + Send + Sync + 'static> From<E> for Error {
    fn from(cause: E) -> Self {
        Self::new(cause)
    }
}

pub trait Context<T> {
    fn context(self, words: impl Display) -> Result<T>;
    fn with_context<W: Display>(self, words: impl FnOnce() -> W) -> Result<T>;
}

impl<T, E: Into<Error>> Context<T> for std::result::Result<T, E> {
    fn context(self, words: impl Display) -> Result<T> {
        self.map_err(|error| error.into().context(words))
    }

    fn with_context<W: Display>(self, words: impl FnOnce() -> W) -> Result<T> {
        self.map_err(|error| error.into().context(words()))
    }
}

impl<T> Context<T> for Option<T> {
    fn context(self, words: impl Display) -> Result<T> {
        self.ok_or_else(|| Error::msg(words))
    }

    fn with_context<W: Display>(self, words: impl FnOnce() -> W) -> Result<T> {
        self.ok_or_else(|| Error::msg(words()))
    }
}

#[macro_export]
macro_rules! fault {
    ($words:literal $($rest:tt)*) => { $crate::error::Error::msg(::std::format!($words $($rest)*)) };
    ($cause:expr $(,)?) => { $crate::error::Error::msg($cause) };
}

#[macro_export]
macro_rules! bail {
    ($($words:tt)*) => { return ::std::result::Result::Err($crate::fault!($($words)*).into()) };
}

#[macro_export]
macro_rules! ensure {
    ($check:expr $(,)?) => {
        if !$check {
            $crate::bail!("{}", ::std::concat!("failed: ", ::std::stringify!($check)));
        }
    };
    ($check:expr, $($words:tt)*) => {
        if !$check {
            $crate::bail!($($words)*);
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn broken() -> Result<u8> {
        "x".parse::<u8>().context("reading").with_context(|| "opening")
    }

    #[test]
    fn keeps_every_reason() {
        let Err(error) = broken() else { return assert!(broken().is_err()) };
        assert_eq!(error.to_string(), "opening");
        assert_eq!(format!("{error:#}"), "opening: reading: invalid digit found in string");
        assert!(error.downcast_ref::<std::num::ParseIntError>().is_some());
    }

    #[test]
    fn macros_format_and_leave() {
        let check = |value: u8| -> Result<u8> {
            ensure!(value < 5, "too big: {value}");
            Ok(value)
        };
        assert_eq!(check(1).ok(), Some(1));
        assert_eq!(check(9).map_err(|error| error.to_string()), Err("too big: 9".into()));
    }
}
