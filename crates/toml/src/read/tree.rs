use crate::{Error, Table, Value};
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Passed,
    Named,
    Dotted,
}

pub(super) enum Node {
    Value(Value),
    Table(Kind, BTreeMap<String, Node>),
    List(Vec<Node>),
}

fn taken(name: &str) -> Error {
    Error::new(format_args!("`{name}` is written twice"))
}

impl Node {
    pub fn table(kind: Kind) -> Self {
        Self::Table(kind, BTreeMap::new())
    }

    pub fn open(&mut self, path: &[String]) -> Result<Branch<'_>, Error> {
        let mut branch = self.branch()?;
        for name in path {
            let next = branch.names.entry(name.clone()).or_insert_with(|| Self::table(Kind::Passed));
            branch = next.branch().map_err(|_| taken(name))?;
        }
        Ok(branch)
    }

    pub fn name_table(&mut self, path: &[String]) -> Result<(), Error> {
        let branch = self.open(path)?;
        if *branch.kind != Kind::Passed || branch.is_listed {
            return Err(taken(&path.join(".")));
        }
        *branch.kind = Kind::Named;
        Ok(())
    }

    pub fn add_to_list(&mut self, path: &[String]) -> Result<(), Error> {
        let Some((last, before)) = path.split_last() else {
            return Err(Error::new("a name is missing"));
        };
        let node = self.open(before)?.names.entry(last.clone()).or_insert_with(|| Self::List(Vec::new()));
        let Self::List(tables) = node else {
            return Err(taken(last));
        };
        tables.push(Self::table(Kind::Named));
        Ok(())
    }

    pub fn finished(self) -> Result<Table, Error> {
        match self.value() {
            Value::Table(table) => Ok(table),
            _ => Err(Error::new("a table is missing")),
        }
    }

    fn value(self) -> Value {
        match self {
            Self::Value(value) => value,
            Self::Table(_, names) => {
                Value::Table(names.into_iter().map(|(name, node)| (name, node.value())).collect())
            }
            Self::List(tables) => Value::Array(tables.into_iter().map(Self::value).collect()),
        }
    }

    fn branch(&mut self) -> Result<Branch<'_>, Error> {
        match self {
            Self::Table(kind, names) => Ok(Branch { kind, names, is_listed: false }),
            Self::List(tables) => match tables.last_mut() {
                Some(Self::Table(kind, names)) => Ok(Branch { kind, names, is_listed: true }),
                _ => Err(Error::new("a table is missing")),
            },
            Self::Value(_) => Err(Error::new("a value is not a table")),
        }
    }
}

pub(super) struct Branch<'a> {
    kind: &'a mut Kind,
    names: &'a mut BTreeMap<String, Node>,
    is_listed: bool,
}

impl Branch<'_> {
    pub fn insert(self, path: &[String], value: Value) -> Result<(), Error> {
        let Some((last, before)) = path.split_last() else {
            return Err(Error::new("a name is missing"));
        };
        let mut names = self.names;
        for name in before {
            let next = names.entry(name.clone()).or_insert_with(|| Node::table(Kind::Dotted));
            let Node::Table(Kind::Dotted, inner) = next else {
                return Err(taken(name));
            };
            names = inner;
        }
        match names.entry(last.clone()) {
            Entry::Vacant(place) => {
                place.insert(Node::Value(value));
                Ok(())
            }
            Entry::Occupied(_) => Err(taken(last)),
        }
    }
}
