use std::collections::BTreeMap;
use std::fmt::Write;
use std::io;

pub fn embed_texts(folder: &str, output: &str) -> io::Result<()> {
    let mut code = String::from("static LANGUAGES: &[(&str, &[(&str, &str)])] = &[\n");
    for (language, content) in crate::toml_files(folder)? {
        let table = content
            .parse()
            .map_err(|error| io::Error::other(format!("{language}: {error}")))?;
        let mut texts = BTreeMap::new();
        flatten("", table, &mut texts);
        let _ = writeln!(code, "    ({language:?}, &[");
        for (name, text) in texts {
            let _ = writeln!(code, "        ({name:?}, {text:?}),");
        }
        code.push_str("    ]),\n");
    }
    code.push_str("];\n");
    crate::write_code(output, &code)
}

fn flatten(section: &str, table: toml::Table, texts: &mut BTreeMap<String, String>) {
    for (name, value) in table {
        let name = if section.is_empty() {
            name
        } else {
            format!("{section}.{name}")
        };
        match value {
            toml::Value::String(text) => {
                texts.insert(name, text);
            }
            toml::Value::Table(nested) => flatten(&name, nested, texts),
            _ => {}
        }
    }
}
