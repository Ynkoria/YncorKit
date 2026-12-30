use yncorkit_performance::Measurement;

fn main() {
    let measured = Measurement::take();
    for check in measured.checks() {
        println!("{check:?}");
    }
    let usage = measured.programs.iter().map(|program| (program.memory >> 20, program.processor));
    println!("{:?}", usage.collect::<Vec<_>>());
}
