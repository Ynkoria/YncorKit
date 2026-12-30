use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;
use yncorkit_platform::process::Process;
use yncorkit_platform::startup::description;

const SHOWN: usize = 3;
const LEAST_PROCESSOR: f32 = 0.01;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProgramUse {
    pub name: String,
    pub memory: u64,
    pub processor: f32,
}

pub fn programs(earlier: &[Process], later: &[Process], available: Duration) -> Vec<ProgramUse> {
    let before: HashMap<_, _> =
        earlier.iter().map(|process| (process.id, (&process.program, process.processor))).collect();
    let mut programs: HashMap<&Path, ProgramUse> = HashMap::new();
    for process in later {
        let used = match before.get(&process.id) {
            Some((program, used)) if *program == &process.program => {
                process.processor.saturating_sub(*used)
            }
            _ => process.processor,
        };
        let program = programs.entry(&process.program).or_default();
        program.memory += process.memory;
        if !available.is_zero() {
            program.processor += used.as_secs_f32() / available.as_secs_f32();
        }
    }
    let programs = programs.into_iter().map(|(path, usage)| (path.to_owned(), usage));
    busiest(programs.collect())
        .into_iter()
        .map(|(path, usage)| ProgramUse { name: name_of(&path), ..usage })
        .collect()
}

fn busiest(mut programs: Vec<(PathBuf, ProgramUse)>) -> Vec<(PathBuf, ProgramUse)> {
    programs.sort_by(|(_, first), (_, second)| second.processor.total_cmp(&first.processor));
    let by_processor = programs.iter().take(SHOWN);
    let mut chosen: Vec<_> =
        by_processor.filter(|(_, usage)| usage.processor >= LEAST_PROCESSOR).cloned().collect();
    programs.sort_by_key(|(_, usage)| std::cmp::Reverse(usage.memory));
    for program in programs.into_iter().take(SHOWN) {
        if !chosen.iter().any(|(path, _)| *path == program.0) {
            chosen.push(program);
        }
    }
    chosen
}

fn name_of(program: &Path) -> String {
    let file_name = || program.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    description(program).unwrap_or_else(file_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process(id: u32, program: &str, memory: u64, seconds: u64) -> Process {
        Process {
            id,
            program: program.into(),
            memory,
            reserved: memory,
            processor: Duration::from_secs(seconds),
            age: Duration::from_secs(100),
        }
    }

    #[test]
    fn processes_of_one_program_are_added_together() {
        let earlier = [process(1, "C:/a/web.exe", 10, 50), process(2, "C:/a/web.exe", 10, 5)];
        let later = [
            process(1, "C:/a/web.exe", 20, 51),
            process(2, "C:/a/web.exe", 30, 6),
            process(3, "C:/a/note.exe", 5, 0),
        ];
        let found = programs(&earlier, &later, Duration::from_secs(8));
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].name.as_str(), found[0].memory), ("web", 50));
        assert!((found[0].processor - 0.25).abs() < 0.001);
        assert_eq!(found[1].processor, 0.);
    }
}
