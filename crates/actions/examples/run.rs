use yncorkit_actions::{ALL_ACTIONS, ALL_REPAIRS};

fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let [step, name] = arguments.as_slice() else {
        println!("Usage: run <state|run|undo> <name>");
        return;
    };
    let Some(action) = ALL_ACTIONS.into_iter().chain(ALL_REPAIRS).find(|action| action.name() == name) else {
        println!("Unknown name: {name}");
        return;
    };
    match step.as_str() {
        "run" => println!("{:?}", action.run()),
        "undo" => println!("{:?}", action.undo()),
        _ => println!("can undo: {}", action.can_undo()),
    }
}
