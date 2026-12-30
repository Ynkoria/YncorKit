use super::DEEPEST;
use crate::Error;

pub(super) struct Letters<'a> {
    all: &'a str,
    pub(super) rest: &'a str,
}

impl<'a> Letters<'a> {
    pub fn new(all: &'a str) -> Self {
        Self { all, rest: all }
    }

    pub fn line(&self) -> usize {
        let read = &self.all.as_bytes()[..self.all.len() - self.rest.len()];
        read.iter().filter(|letter| **letter == b'\n').count() + 1
    }

    pub fn is_done(&self) -> bool {
        self.rest.is_empty()
    }

    pub fn peek(&self) -> Option<u8> {
        self.rest.as_bytes().first().copied()
    }

    pub fn take(&mut self, wanted: &str) -> bool {
        let rest = self.rest.strip_prefix(wanted);
        self.rest = rest.unwrap_or(self.rest);
        rest.is_some()
    }

    pub fn need(&mut self, wanted: &str) -> Result<(), Error> {
        if self.take(wanted) { Ok(()) } else { Err(Error::new(format_args!("`{wanted}` is missing"))) }
    }

    pub fn take_while(&mut self, wanted: impl Fn(u8) -> bool) -> &'a str {
        let end = self.rest.bytes().position(|letter| !wanted(letter)).unwrap_or(self.rest.len());
        let (taken, rest) = self.rest.split_at(end);
        self.rest = rest;
        taken
    }

    pub fn skip_blank(&mut self) {
        self.take_while(|letter| matches!(letter, b' ' | b'\t'));
    }

    pub fn skip_lines(&mut self) -> Result<(), Error> {
        loop {
            self.skip_blank();
            if self.peek() == Some(b'#') {
                self.skip_note()?;
            }
            if !self.new_line() {
                return Ok(());
            }
        }
    }

    pub fn new_line(&mut self) -> bool {
        self.take("\n") || self.take("\r\n")
    }

    pub fn end_line(&mut self) -> Result<(), Error> {
        self.skip_blank();
        if self.peek() == Some(b'#') {
            self.skip_note()?;
        }
        if self.is_done() || self.new_line() { Ok(()) } else { Err(Error::new("the line should end here")) }
    }

    pub fn path(&mut self) -> Result<Vec<String>, Error> {
        let mut names = Vec::new();
        loop {
            self.skip_blank();
            names.push(self.name()?);
            self.skip_blank();
            if !self.take(".") {
                return Ok(names);
            }
            if names.len() > DEEPEST {
                return Err(Error::new("too many names inside each other"));
            }
        }
    }

    fn name(&mut self) -> Result<String, Error> {
        match self.peek() {
            Some(b'"') => self.quoted(),
            Some(b'\'') => self.plain(),
            _ => {
                let name = self.take_while(|letter| letter.is_ascii_alphanumeric() || matches!(letter, b'_' | b'-'));
                if name.is_empty() { Err(Error::new("a name is missing")) } else { Ok(name.to_owned()) }
            }
        }
    }

    fn skip_note(&mut self) -> Result<(), Error> {
        let note = self.take_while(|letter| letter != b'\n');
        let note = note.strip_suffix('\r').unwrap_or(note);
        if note.bytes().any(is_hidden) { Err(Error::new("a hidden letter in a note")) } else { Ok(()) }
    }
}

pub(super) fn is_hidden(letter: u8) -> bool {
    letter.is_ascii_control() && letter != b'\t'
}
