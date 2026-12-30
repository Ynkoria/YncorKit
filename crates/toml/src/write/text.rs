use crate::{Table, Value};
use std::fmt::Write;

pub(crate) fn text(table: &Table) -> String {
    let mut result = String::new();
    lines(table, "", &mut result);
    result
}

fn lines(table: &Table, path: &str, result: &mut String) {
    for (name, value) in table {
        if tables(value).is_none() {
            write_name(name, result);
            result.push_str(" = ");
            write_value(value, result);
            result.push('\n');
        }
    }
    for (name, value) in table {
        let Some((inner, is_list)) = tables(value) else {
            continue;
        };
        let mut path = if path.is_empty() { String::new() } else { format!("{path}.") };
        write_name(name, &mut path);
        for table in inner {
            let is_passed = !is_list && !table.is_empty() && table.values().all(|value| tables(value).is_some());
            if !is_passed {
                let gap = if result.is_empty() { "" } else { "\n" };
                let line = if is_list { format!("{gap}[[{path}]]\n") } else { format!("{gap}[{path}]\n") };
                result.push_str(&line);
            }
            lines(table, &path, result);
        }
    }
}

fn tables(value: &Value) -> Option<(Vec<&Table>, bool)> {
    match value {
        Value::Table(table) => Some((vec![table], false)),
        Value::Array(values) if !values.is_empty() => {
            let tables = values.iter().map(|value| match value {
                Value::Table(table) => Some(table),
                _ => None,
            });
            tables.collect::<Option<_>>().map(|tables| (tables, true))
        }
        _ => None,
    }
}

fn write_name(name: &str, result: &mut String) {
    let is_simple = |letter: u8| letter.is_ascii_alphanumeric() || matches!(letter, b'_' | b'-');
    if !name.is_empty() && name.bytes().all(is_simple) {
        result.push_str(name);
    } else {
        write_text(name, result);
    }
}

fn write_value(value: &Value, result: &mut String) {
    let mut separator = "";
    match value {
        Value::String(text) => write_text(text, result),
        Value::Integer(number) => result.push_str(&number.to_string()),
        Value::Float(number) if number.is_nan() => result.push_str("nan"),
        Value::Float(number) => result.push_str(&format!("{number:?}")),
        Value::Boolean(is_set) => result.push_str(if *is_set { "true" } else { "false" }),
        Value::Array(values) => {
            result.push('[');
            for value in values {
                result.push_str(separator);
                write_value(value, result);
                separator = ", ";
            }
            result.push(']');
        }
        Value::Table(table) => {
            result.push('{');
            for (name, value) in table {
                result.push_str(if separator.is_empty() { " " } else { separator });
                write_name(name, result);
                result.push_str(" = ");
                write_value(value, result);
                separator = ", ";
            }
            result.push_str(if separator.is_empty() { "}" } else { " }" });
        }
    }
}

fn write_text(text: &str, result: &mut String) {
    result.push('"');
    for letter in text.chars() {
        match letter {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            _ if letter.is_ascii_control() => {
                let _ = write!(result, "\\u{:04X}", u32::from(letter));
            }
            _ => result.push(letter),
        }
    }
    result.push('"');
}
