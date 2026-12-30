use super::*;
use minisign::{KeyAlgorithm, KeyPair, PublicKey};
use std::collections::BTreeMap;
use std::io::Cursor;

fn text(name: &str, private: Option<&str>) -> Text {
    Text {
        title: format!("{name} çalışmıyor"),
        description: format!("Windows, {name} için gereken bir dosyayı bulamadı."),
        steps: "1. Bilgisayarı yeniden başlatın.\n2. Sürerse güncelleyin.".to_owned(),
        private: private.map(str::to_owned),
    }
}

fn problem(number: u32) -> Problem {
    let name = format!("problem_{number:05}");
    let rule = ProblemRule {
        channel: "System".to_owned(),
        sources: vec![format!("Source-{}", number / 2), "Shared".to_owned()],
        event_ids: if number.is_multiple_of(5) { Vec::new() } else { vec![number, 7] },
        days: 7,
        min_count: 2,
        status: Status::Manual,
        priority: 3,
        contains_any: if number.is_multiple_of(2) { vec!["0x80070005".to_owned()] } else { Vec::new() },
        data: (number.is_multiple_of(3)).then(|| (1, vec!["0".to_owned(), number.to_string()], true)),
        group_by: (number.is_multiple_of(4)).then_some(0),
        resolved_by: (number.is_multiple_of(7)).then_some((19, 1)),
        check_service: number % 2 == 1,
        store_name: false,
    };
    let mut texts = BTreeMap::from([("en".to_owned(), text(&name, None))]);
    if number.is_multiple_of(2) {
        texts.insert("tr".to_owned(), text(&name, Some("gizli")));
    }
    Problem { name, rule: (number % 10 != 9).then_some(rule), texts }
}

fn sample(count: u32) -> Vec<u8> {
    build((0..count).map(problem).collect()).unwrap_or_default()
}

fn open(data: Vec<u8>) -> Result<Database, Error> {
    Database::open(data.leak())
}

fn sign(data: Vec<u8>) -> (Vec<u8>, String) {
    let pair = KeyPair::generate_unencrypted_keypair(KeyAlgorithm::Ed25519).unwrap_or_else(|_| unreachable!());
    let signature = |header: &[u8]| {
        let signature = minisign::sign(None, &pair.sk, Cursor::new(header), None, None);
        signature.ok().map(|signature| signature.into_string())
    };
    let key = PublicKey::to_base64(&pair.pk);
    (attach_signature(data, signature).unwrap_or_default(), key)
}

#[test]
fn everything_is_read_back() {
    let database = open(sample(2000)).unwrap_or_default();
    assert_eq!((database.problem_count(), database.names().count()), (2000, 2000));
    assert_eq!(database.languages().collect::<Vec<_>>(), ["en", "tr"]);
    for number in 0..2000 {
        let source = problem(number);
        assert_eq!(database.text("en", &source.name).as_ref(), source.texts.get("en"));
        assert_eq!(database.text("tr", &source.name).as_ref(), source.texts.get("tr"));
        let name = format!("SOURCE-{}", number / 2);
        let found = database.candidates("System", &name, number).find(|rule| rule.name == source.name);
        let Some(wanted) = source.rule else {
            assert!(found.is_none());
            continue;
        };
        let Some(found) = found else {
            unreachable!("{}", source.name);
        };
        assert_eq!(found.sources.iter().collect::<Vec<_>>(), wanted.sources);
        assert_eq!(found.event_ids.iter().collect::<Vec<_>>(), wanted.event_ids);
        assert_eq!(found.contains_any.iter().collect::<Vec<_>>(), wanted.contains_any);
        assert_eq!(found.data.map(|data| (data.index as u32, data.values.iter().map(str::to_owned).collect(), data.equals)), wanted.data);
        assert_eq!(found.group_by.map(|index| index as u32), wanted.group_by);
        assert_eq!(found.resolved_by.map(|by| (by.event_id, by.index as u32)), wanted.resolved_by);
        assert_eq!((found.days, found.min_count, found.priority), (7, 2, 3));
        assert_eq!((found.status, found.check_service), (Status::Manual, wanted.check_service));
    }
    assert!(database.text("en", "missing").is_none());
    assert!(database.text("de", "problem_00001").is_none());
    assert_eq!(database.candidates("System", "Missing", 1).count(), 0);
}

#[test]
fn empty_database_opens() {
    let database = open(sample(0)).unwrap_or_default();
    assert_eq!(database.problem_count(), 0);
    assert_eq!(database.candidates("System", "disk", 7).count(), 0);
    assert_eq!(Database::default().candidates("System", "disk", 7).count(), 0);
}

#[test]
fn same_content_gives_the_same_file() {
    assert_eq!(sample(50), sample(50));
}

#[test]
fn contents_are_not_readable() {
    let data = sample(50);
    for word in ["problem_0", "System", "Windows"] {
        assert!(!data.windows(word.len()).any(|part| part == word.as_bytes()), "{word}");
    }
}

#[test]
fn names_cannot_repeat() {
    assert!(matches!(build(vec![problem(1), problem(1)]), Err(Error::Problem(_))));
}

#[test]
fn long_event_lists_are_refused() {
    let mut long = problem(1);
    if let Some(rule) = &mut long.rule {
        rule.event_ids = (0..17).collect();
    }
    assert!(matches!(build(vec![long]), Err(Error::Problem(_))));
}

#[test]
fn damaged_files_never_open_wrongly() {
    let data = sample(20);
    let original = open(data.clone()).unwrap_or_default();
    assert_eq!(open(b"PK".to_vec()).err(), Some(Error::NotADatabase));
    for length in (0..data.len()).step_by(37) {
        let database = open(data[..length].to_vec()).unwrap_or_default();
        assert!(database.names().all(|name| {
            let text = database.text("en", name);
            text.is_none() || text == original.text("en", name)
        }));
    }
    for place in (20..data.len()).step_by(11) {
        let mut changed = data.clone();
        changed[place] ^= 1;
        let database = open(changed).unwrap_or_default();
        for name in database.names() {
            let text = database.text("en", name);
            assert!(text.is_none() || text == original.text("en", name));
        }
    }
}

#[test]
fn only_the_right_signature_opens() {
    let data = sample(20);
    let (signed, key) = sign(data.clone());
    let (_, other_key) = sign(data.clone());
    let database = Database::open_signed(signed.clone(), &[&other_key, &key]).unwrap_or_default();
    assert_eq!(database.problem_count(), 20);
    assert!(database.text("en", "problem_00001").is_some());
    let refused = |data: Vec<u8>, keys: &[&str]| Database::open_signed(data, keys).err();
    assert_eq!(refused(signed.clone(), &[&other_key]), Some(Error::BadSignature));
    assert_eq!(refused(signed.clone(), &[]), Some(Error::BadSignature));
    assert_eq!(refused(data, &[&key]), Some(Error::BadSignature));
}

#[test]
fn swapped_contents_are_refused() {
    let (signed, key) = sign(sample(20));
    let start = 64;
    let (other, _) = sign(sample(21));
    let mut mixed = other;
    mixed[..start].copy_from_slice(&signed[..start]);
    assert!(Database::open_signed(mixed, &[&key]).is_err());
}
