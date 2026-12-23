use std::time::Instant;
use yncorkit_scan::{ALL_CHECKS, Period};

fn main() {
    let wanted = std::env::args().nth(1).unwrap_or_default();
    let period = Period::EVERY.into_iter().find(|period| period.name() == wanted);
    let period = period.unwrap_or_default();
    let start = Instant::now();
    std::thread::scope(|scope| {
        for check in ALL_CHECKS {
            scope.spawn(move || {
                let result = check.run(period);
                println!("{:?} {:?}", check, start.elapsed());
                match result {
                    Ok(findings) => findings.iter().for_each(|finding| {
                        println!("  {:?} {} [{}] x{} priority {}", finding.status, finding.name, finding.subject.reveal(), finding.count, finding.priority);
                    }),
                    Err(error) => println!("  ERROR {error}"),
                }
            });
        }
    });
    println!("total {:?}", start.elapsed());
}
