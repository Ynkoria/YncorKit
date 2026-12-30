use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::{Duration, Instant};
use yncorkit_database::{Database, Problem, ProblemRule, Status, Text, build};
use yncorkit_scan::{problem_names, problem_text};

const LANGUAGES: [&str; 10] = ["de", "en", "es", "fr", "ja", "ko", "pt", "ru", "tr", "zh"];
const ROUNDS: u32 = 20;

fn main() {
    let count = std::env::args().nth(1).and_then(|count| count.parse().ok()).unwrap_or(10_000);
    let problems = trial_problems(count);
    let size: usize = problems.iter().flat_map(|problem| problem.texts.values()).map(size_of_text).sum();
    let start = Instant::now();
    let data = build(problems).unwrap_or_default();
    println!("build {:?}, texts {size}, file {}", start.elapsed(), data.len());
    let data: &'static [u8] = data.leak();
    println!("open {:?}", best(|| Database::open(data).unwrap_or_default().problem_count()));
    let database = Database::open(data).unwrap_or_default();
    let numbers: Vec<_> = (0..10_000).map(|number| number * 7919 % count).collect();
    let sources: Vec<_> = numbers.iter().map(|number| source(*number)).collect();
    let lookup = || {
        let found = sources.iter().zip(&numbers).map(|(source, number)| database.candidates("System", source, 1000 + number % 50).count());
        found.sum::<usize>()
    };
    println!("10000 lookups {:?}, found {}", best(lookup), lookup());
    let start = Instant::now();
    black_box(database.text("tr", "trial_00001"));
    println!("first text {:?}", start.elapsed());
    let names: Vec<_> = numbers.iter().take(1000).map(|number| format!("trial_{number:05}")).collect();
    let texts = || names.iter().filter_map(|name| database.text("tr", name)).map(|text| size_of_text(&text)).sum::<usize>();
    println!("1000 texts {:?}, {} bytes", best(texts), texts());
}

fn best<T>(work: impl Fn() -> T) -> Duration {
    let run = |_| {
        let start = Instant::now();
        black_box(work());
        start.elapsed()
    };
    (0..ROUNDS).map(run).min().unwrap_or_default()
}

fn source(number: u32) -> String {
    format!("Trial-Source-{}", number / 2)
}


fn size_of_text(text: &Text) -> usize {
    text.title.len() + text.description.len() + text.steps.len()
}

fn trial_problems(count: u32) -> Vec<Problem> {
    let names: Vec<_> = problem_names().collect();
    let mut known = BTreeMap::new();
    for language in LANGUAGES {
        let texts: Vec<_> = names.iter().filter_map(|name| problem_text(language, name)).collect();
        known.insert(language, texts);
    }
    (0..count).map(|number| trial_problem(number, &known)).collect()
}

fn trial_problem(number: u32, known: &BTreeMap<&str, Vec<Text>>) -> Problem {
    let mut texts = BTreeMap::new();
    for (language, list) in known {
        let pick = |step: u32| &list[(number.wrapping_mul(step) >> 3) as usize % list.len()];
        let code = number.wrapping_mul(2_654_435_761);
        let text = Text {
            title: format!("{} (0x{code:08x})", pick(31).title),
            description: format!("{} {}", pick(101).description, pick(577).description),
            steps: format!("{}\n{} KB{}", pick(211).steps, pick(733).steps, code % 9_000_000),
            private: None,
        };
        texts.insert((*language).to_owned(), text);
    }
    let rule = ProblemRule {
        channel: "System".to_owned(),
        sources: vec![source(number)],
        event_ids: vec![1000 + number % 50],
        days: 7,
        min_count: 1,
        status: Status::Manual,
        priority: 5,
        contains_any: Vec::new(),
        data: None,
        group_by: None,
        resolved_by: None,
        check_service: false,
        store_name: false,
    };
    Problem { name: format!("trial_{number:05}"), rule: Some(rule), texts }
}
