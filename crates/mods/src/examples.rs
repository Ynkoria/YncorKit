use crate::{Condition, FileKind, Folder, Mod, Start, Step};

pub fn examples(text: impl Fn(&str) -> String) -> Vec<Mod> {
    let words = |name: &str| text(&format!("mods.example.{name}"));
    let example = |name: &str, start, steps| Mod { name: words(name), start, steps };
    vec![
        example(
            "downloads",
            Start::NewFile { folder: Folder::Downloads },
            vec![Step::If {
                condition: Condition::FileKind { kind: FileKind::Picture },
                then: vec![
                    Step::MoveFile { folder: Folder::Pictures },
                    Step::Notify { text: words("downloads_message") },
                ],
                otherwise: Vec::new(),
            }],
        ),
        example(
            "focus",
            Start::Wheel,
            vec![
                Step::Volume { percent: 20 },
                Step::Wait { minutes: 45 },
                Step::Notify { text: words("focus_message") },
            ],
        ),
        example(
            "battery",
            Start::LowBattery { percent: 20 },
            vec![Step::Notify { text: words("battery_message") }],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_example_is_complete() {
        for example in examples(str::to_owned) {
            assert_eq!((example.check(), example.unfinished()), (Ok(()), 0), "{}", example.name);
            assert!(example.has_valid_values());
        }
    }
}
