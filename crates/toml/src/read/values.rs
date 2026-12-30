use super::letters::{Letters, is_hidden};
use super::tree::{Kind, Node};
use super::{DEEPEST, numbers};
use crate::{Error, Value};

impl Letters<'_> {
    pub fn pair(&mut self, depth: usize) -> Result<(Vec<String>, Value), Error> {
        let names = self.path()?;
        self.need("=")?;
        self.skip_blank();
        Ok((names, self.value(depth)?))
    }

    fn value(&mut self, depth: usize) -> Result<Value, Error> {
        if depth > DEEPEST {
            return Err(Error::new("too many values inside each other"));
        }
        match self.peek() {
            Some(b'"') if self.take("\"\"\"") => self.long(true).map(Value::String),
            Some(b'\'') if self.take("'''") => self.long(false).map(Value::String),
            Some(b'"') => self.quoted().map(Value::String),
            Some(b'\'') => self.plain().map(Value::String),
            Some(b'[') => self.list(depth),
            Some(b'{') => self.inline(depth),
            _ => {
                let word = self.take_while(|letter| {
                    letter.is_ascii_alphanumeric() || matches!(letter, b'_' | b'-' | b'+' | b'.' | b':')
                });
                match word {
                    "true" => Ok(Value::Boolean(true)),
                    "false" => Ok(Value::Boolean(false)),
                    _ => numbers::number(word),
                }
            }
        }
    }

    fn list(&mut self, depth: usize) -> Result<Value, Error> {
        self.need("[")?;
        let mut values = Vec::new();
        loop {
            self.skip_lines()?;
            if self.take("]") {
                return Ok(Value::Array(values));
            }
            values.push(self.value(depth + 1)?);
            self.skip_lines()?;
            if !self.take(",") {
                self.need("]")?;
                return Ok(Value::Array(values));
            }
        }
    }

    fn inline(&mut self, depth: usize) -> Result<Value, Error> {
        self.need("{")?;
        let mut table = Node::table(Kind::Named);
        loop {
            self.skip_lines()?;
            if self.take("}") {
                break;
            }
            let (names, value) = self.pair(depth + 1)?;
            table.open(&[])?.insert(&names, value)?;
            self.skip_lines()?;
            if !self.take(",") {
                self.need("}")?;
                break;
            }
        }
        table.finished().map(Value::Table)
    }

    pub fn plain(&mut self) -> Result<String, Error> {
        self.need("'")?;
        let text = self.take_while(|letter| letter != b'\'' && !is_hidden(letter));
        self.need("'")?;
        Ok(text.to_owned())
    }

    pub fn quoted(&mut self) -> Result<String, Error> {
        self.need("\"")?;
        let mut text = String::new();
        loop {
            text += self.take_while(|letter| !matches!(letter, b'"' | b'\\') && !is_hidden(letter));
            if !self.take("\\") {
                self.need("\"")?;
                return Ok(text);
            }
            text.push(self.escaped()?);
        }
    }

    fn long(&mut self, has_escapes: bool) -> Result<String, Error> {
        let quote = if has_escapes { "\"" } else { "'" };
        let letter = quote.as_bytes()[0];
        let mut text = String::new();
        self.new_line();
        loop {
            text += self.take_while(|next| next != letter && next != b'\\' && !is_hidden(next));
            if self.peek() == Some(letter) {
                let count = self.take_while(|next| next == letter).len();
                if count > 5 {
                    return Err(Error::new("too many quotes"));
                }
                text += &quote.repeat(if count >= 3 { count - 3 } else { count });
                if count >= 3 {
                    return Ok(text);
                }
            } else if self.take("\r\n") {
                text.push_str("\r\n");
            } else if self.take("\n") {
                text.push('\n');
            } else if !self.take("\\") {
                return Err(Error::new("the text does not end"));
            } else if !has_escapes {
                text.push('\\');
            } else if !self.joins_lines() {
                text.push(self.escaped()?);
            }
        }
    }

    fn joins_lines(&mut self) -> bool {
        let after = self.rest.trim_start_matches([' ', '\t']);
        let joins = after.starts_with('\n') || after.starts_with("\r\n");
        if joins {
            self.skip_blank();
            while self.new_line() {
                self.skip_blank();
            }
        }
        joins
    }

    fn escaped(&mut self) -> Result<char, Error> {
        let bad = || Error::new("an unknown letter after `\\`");
        let kind = self.rest.chars().next().filter(char::is_ascii).ok_or_else(bad)?;
        self.rest = &self.rest[1..];
        let length = match kind {
            'b' => return Ok('\u{8}'),
            't' => return Ok('\t'),
            'n' => return Ok('\n'),
            'f' => return Ok('\u{c}'),
            'r' => return Ok('\r'),
            'e' => return Ok('\u{1b}'),
            '"' | '\\' => return Ok(kind),
            'x' => 2,
            'u' => 4,
            'U' => 8,
            _ => return Err(bad()),
        };
        let digits = self.rest.get(..length).filter(|digits| digits.bytes().all(|digit| digit.is_ascii_hexdigit()));
        let letter = digits.and_then(|digits| u32::from_str_radix(digits, 16).ok()).and_then(char::from_u32);
        self.rest = self.rest.get(length..).unwrap_or_default();
        letter.ok_or_else(bad)
    }
}
