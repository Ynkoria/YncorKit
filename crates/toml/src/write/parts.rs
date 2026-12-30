use super::{Writer, Written, inside};
use crate::{Error, Table, Value};
use serde::Serialize;
use serde::ser::{
    SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTuple, SerializeTupleStruct,
    SerializeTupleVariant,
};

#[derive(Default)]
pub(crate) struct List(Vec<Value>);

#[derive(Default)]
pub(crate) struct Pairs {
    table: Table,
    name: Option<String>,
}

pub(crate) struct Choice<T> {
    pub name: &'static str,
    pub inner: T,
}

impl List {
    fn add<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        let value = value.serialize(Writer)?;
        self.0.push(value.ok_or_else(|| Error::new("a list cannot have an empty place"))?);
        Ok(())
    }
}

impl Pairs {
    fn add<T: Serialize + ?Sized>(&mut self, name: String, value: &T) -> Result<(), Error> {
        if let Some(value) = value.serialize(Writer)? {
            self.table.insert(name, value);
        }
        Ok(())
    }
}

impl SerializeSeq for List {
    type Ok = Option<Value>;
    type Error = Error;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.add(value)
    }

    fn end(self) -> Written {
        Ok(Some(Value::Array(self.0)))
    }
}

impl SerializeTuple for List {
    type Ok = Option<Value>;
    type Error = Error;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.add(value)
    }

    fn end(self) -> Written {
        SerializeSeq::end(self)
    }
}

impl SerializeTupleStruct for List {
    type Ok = Option<Value>;
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.add(value)
    }

    fn end(self) -> Written {
        SerializeSeq::end(self)
    }
}

impl SerializeTupleVariant for Choice<List> {
    type Ok = Option<Value>;
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.inner.add(value)
    }

    fn end(self) -> Written {
        Ok(Some(inside(self.name, Value::Array(self.inner.0))))
    }
}

impl SerializeMap for Pairs {
    type Ok = Option<Value>;
    type Error = Error;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, name: &T) -> Result<(), Error> {
        self.name = match name.serialize(Writer)? {
            Some(Value::String(name)) => Some(name),
            Some(Value::Integer(name)) => Some(name.to_string()),
            _ => return Err(Error::new("a name should be a text")),
        };
        Ok(())
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        let name = self.name.take().ok_or_else(|| Error::new("a name is missing"))?;
        self.add(name, value)
    }

    fn end(self) -> Written {
        Ok(Some(Value::Table(self.table)))
    }
}

impl SerializeStruct for Pairs {
    type Ok = Option<Value>;
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, name: &'static str, value: &T) -> Result<(), Error> {
        self.add(name.to_owned(), value)
    }

    fn end(self) -> Written {
        SerializeMap::end(self)
    }
}

impl SerializeStructVariant for Choice<Pairs> {
    type Ok = Option<Value>;
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, name: &'static str, value: &T) -> Result<(), Error> {
        self.inner.add(name.to_owned(), value)
    }

    fn end(self) -> Written {
        Ok(Some(inside(self.name, Value::Table(self.inner.table))))
    }
}
