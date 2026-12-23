use std::sync::atomic::AtomicBool;
use std::time::Instant;
use yncorkit_cleanup::{Contents, Plan};

fn main() {
    let plan = Plan::parse(include_str!("../../../plugins/disk_cleanup/cleanup.toml"));
    for category in plan.into_iter().flat_map(|plan| plan.category) {
        let start = Instant::now();
        let contents = Contents::find(&category, &AtomicBool::new(false));
        println!(
            "{}: {} files, {} MB, {:?}",
            category.name,
            contents.count(),
            contents.bytes() >> 20,
            start.elapsed()
        );
    }
}
