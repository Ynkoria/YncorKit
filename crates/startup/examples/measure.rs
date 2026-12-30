use std::time::Instant;

fn main() {
    let start = Instant::now();
    let apps = yncorkit_startup::startup_apps();
    let enabled = apps.iter().filter(|app| app.enabled).count();
    let running = apps.iter().filter(|app| app.usage.is_some()).count();
    println!("{} apps, {enabled} enabled, {running} running, {:?}", apps.len(), start.elapsed());
}
