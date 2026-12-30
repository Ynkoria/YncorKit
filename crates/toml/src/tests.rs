use super::*;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Side {
    #[default]
    FarLeft,
    At(u8),
    Between {
        first: f32,
        last: f32,
    },
}

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct All {
    name: String,
    size: Option<f32>,
    missing: Option<u8>,
    sides: Vec<Side>,
    side: Side,
    pair: (i64, bool),
    names: BTreeMap<String, Vec<u32>>,
    rows: Vec<Row>,
}

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
struct Row {
    #[serde(default)]
    text: String,
    inner: BTreeMap<String, Row>,
}

#[test]
fn what_is_written_is_read_again() {
    let row = |text: &str| Row { text: text.into(), inner: BTreeMap::new() };
    let inner = BTreeMap::from([("a b".into(), row("\"\\\n\u{1}\tğ")), (String::new(), row("'"))]);
    let all = All {
        name: "ad = \"x\" # \u{1f600}".into(),
        size: Some(0.1),
        missing: None,
        sides: vec![Side::FarLeft, Side::At(3), Side::Between { first: -1., last: 1e20 }],
        side: Side::At(9),
        pair: (i64::MIN, true),
        names: BTreeMap::from([("x.y".into(), vec![1, u32::MAX]), ("z".into(), vec![])]),
        rows: vec![row("1"), Row { text: "2".into(), inner }],
    };
    let text = to_string(&all).unwrap_or_default();
    assert!(text.contains("size = 0.1\n") && !text.contains("missing"), "{text}");
    assert_eq!(from_str(&text), Ok(all), "{text}");
}

#[test]
fn every_way_of_writing_is_known() {
    let text = "\u{feff}# note\r\na.b.\"c d\" = 0x_f\n".replace("0x_f", "0xF_f")
        + "a.e = [ 1, # one\n  2,\n]\r\nf = { x = 'C:\\n', y.z = -1_0.5e-1, }\n"
        + "m = \"\"\"\nline \\\n   next\\u00e7\"\"\"\"\nl = '''\n\\'a'''\ni = -inf\n"
        + "[t.u]\nv = +7\n[t]\nw = true\n[[r]]\n[r.s]\nk = 1\n[[r]]\nn = 0b11\n";
    let table = text.parse::<Table>().unwrap_or_default();
    let shown = write::text(&table);
    let wanted = "f = 1";
    assert_ne!(shown, wanted);
    let part = |names: &[&str]| {
        let mut value = Value::Table(table.clone());
        for name in names {
            value = match value {
                Value::Table(mut table) => table.remove(*name)?,
                Value::Array(mut values) => values.swap_remove(name.parse().ok()?),
                _ => return None,
            };
        }
        Some(value)
    };
    assert_eq!(part(&["a", "b", "c d"]), Some(Value::Integer(255)));
    assert_eq!(part(&["a", "e", "1"]), Some(Value::Integer(2)));
    assert_eq!(part(&["f", "x"]), Some(Value::String("C:\\n".into())));
    assert_eq!(part(&["f", "y", "z"]), Some(Value::Float(-1.05)));
    assert_eq!(part(&["m"]), Some(Value::String("line nextç\"".into())));
    assert_eq!(part(&["l"]), Some(Value::String("\\'a".into())));
    assert_eq!(part(&["i"]), Some(Value::Float(f64::NEG_INFINITY)));
    assert_eq!(part(&["t", "u", "v"]), Some(Value::Integer(7)));
    assert_eq!(part(&["r", "0", "s", "k"]), Some(Value::Integer(1)));
    assert_eq!(part(&["r", "1", "n"]), Some(Value::Integer(3)));
    assert_eq!(shown.parse(), Ok(table.clone()));
}

#[test]
fn bad_texts_are_refused() {
    let bad = [
        "a", "a =", "= 1", "a = 1 b = 2", "a = 1\na = 2", "a = 01", "a = 1__0", "a = _1", "a = 1.", "a = .5",
        "a = \"x", "a = 'x\ny'", "a = \"\\q\"", "a = \"\\ud800\"", "a = [1", "a = {b = 1", "a = {b = 1}\na.c = 2",
        "[a]\n[a]", "[a]\n[a.b]\n[a]", "a = 1\n[a]", "[a", "[]", "[[a]\n", "a.b = 1\n[a]", "[[a]]\n[a]",
        "a = []\n[[a]]", "a = 2020-01-01", "a = tru", "a = \"\u{1}\"", "a b = 1", "a = 99999999999999999999",
        "a.b = 1\na.b.c = 2", "[a.b]\nc = 1\n[a]\nb.d = 2",
    ];
    for text in bad {
        assert!(text.parse::<Table>().is_err(), "{text}");
    }
    let deep = format!("a = {}", "[".repeat(100_000));
    assert!(deep.parse::<Table>().is_err());
    assert!(format!("[{}a]", "a.".repeat(100_000)).parse::<Table>().is_err());
    assert_eq!("a = 1\n\nb = ?".parse::<Table>().map_err(|error| error.to_string()), Err("line 3: `` is not a value".into()));
    assert!(from_str::<All>("nmae = \"x\"").is_err() && from_str::<All>("name = 3").is_err());
    assert!(to_string(&3).is_err() && to_string(&BTreeMap::from([("a", u64::MAX)])).is_err());
}
