use super::Bar;
use crate::taskbar::link::Wish;
use crate::taskbar::settings::Link;
use gpui::*;
use std::path::Path;
use yncorkit_platform::bar::{Running, bring, front_app, is_minimized, is_own, minimize};
use yncorkit_platform::{bar, journal, shell};

#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub stem: String,
    pub path: String,
    pub windows: Vec<Running>,
}

pub fn grouped(windows: Vec<Running>) -> Vec<Program> {
    let mut programs: Vec<Program> = Vec::new();
    for window in windows {
        let stem = window.program.file_stem().map_or_else(String::new, |stem| stem.to_string_lossy().to_lowercase());
        let is_own = window.target != window.program;
        let path = window.target.to_string_lossy().into_owned();
        let is_same = |program: &Program| if is_own { program.path == path } else { program.stem == stem };
        match programs.iter_mut().find(|program| is_same(program)) {
            Some(program) => program.windows.push(window),
            None => {
                programs.push(Program { stem, path, windows: vec![window] });
            }
        }
    }
    programs
}

pub fn merged(old: &[Program], new: Vec<Program>) -> Vec<Program> {
    let mut new = new;
    let mut kept = Vec::new();
    for program in old {
        if let Some(place) = new.iter().position(|known| known.stem == program.stem && known.is_store() == program.is_store()) {
            let mut program = new.remove(place);
            program.windows.sort_by_key(|running| running.window.handle);
            kept.push(program);
        }
    }
    kept.extend(new);
    kept
}

impl Program {
    pub fn is_of(&self, link: &Link) -> bool {
        let name = link.name.to_lowercase();
        link.stem().is_some_and(|stem| stem == self.stem)
            || name == self.stem
            || self.is_store() && (link.target.eq_ignore_ascii_case(&self.path) || name == self.name().to_lowercase())
    }

    fn is_store(&self) -> bool {
        self.windows.first().is_some_and(|running| running.target != running.program)
    }

    pub fn name(&self) -> String {
        self.windows.first().map_or_else(|| self.stem.clone(), |running| running.window.app.name.clone())
    }
}

impl Bar {
    pub fn program_of(&self, link: &Link) -> Option<&Program> {
        if link.is_site() {
            return None;
        }
        self.programs.iter().find(|program| program.is_of(link))
    }

    pub fn open_link(&mut self, link: &Link, cx: &mut Context<Self>) {
        let (target, name) = (link.target.clone(), link.name.clone());
        let is_missing = link.is_missing();
        let job = cx.background_spawn(async move {
            !is_missing
                && shell::open(&target, None)
                    .inspect_err(|error| journal::note(format_args!("Could not open a shortcut: {error}")))
                    .is_ok()
        });
        cx.spawn(async move |this, cx| {
            if !job.await {
                let _ = this.update(cx, |this, cx| this.say_missing(&name, cx));
            }
        })
        .detach();
    }

    pub fn open_raised(&self, link: &Link, cx: &mut Context<Self>) {
        let target = link.target.clone();
        cx.background_spawn(async move {
            if let Err(error) = shell::open_raised(&target) {
                journal::note(format_args!("Could not open a program as administrator: {error}"));
            }
        })
        .detach();
    }

    pub fn front(&self) -> isize {
        let front = front_app();
        if is_own(front) { self.before } else { front }
    }

    pub fn give_back(&self) {
        if is_own(front_app()) && self.before != 0 && !is_minimized(self.before) {
            bring(self.before);
        }
    }

    pub fn press_window(&mut self, handle: isize) {
        if self.front() == handle && !is_minimized(handle) {
            minimize(handle);
            self.look_again();
        } else {
            self.show_window(handle);
        }
    }

    pub fn show_window(&mut self, handle: isize) {
        bring(handle);
        self.look_again();
    }

    pub fn open_folder_of(&self, target: &str, cx: &mut Context<Self>) {
        if let Some(folder) = Path::new(target).parent().map(|folder| folder.to_string_lossy().into_owned()) {
            cx.background_spawn(async move {
                let _ = shell::open(&folder, None);
            })
            .detach();
        }
    }

    pub fn wish(&self, wish: Wish) {
        let _ = self.wishes.try_send(wish);
    }

    pub fn close_windows(&mut self, program: &Program) {
        program.windows.iter().for_each(|running| bar::close(running.window.handle));
    }
}

#[cfg(test)]
mod tests {
    use super::{Link, Running, grouped, merged};
    use std::path::PathBuf;
    use yncorkit_platform::shown_app::ShownApp;
    use yncorkit_platform::windows_list::OpenWindow;

    fn running(handle: isize, program: &str) -> Running {
        let app = ShownApp { process: 1, name: program.to_owned() };
        let window = OpenWindow { handle, app, title: program.to_owned() };
        let program = PathBuf::from(format!("C:\\{program}.exe"));
        Running { window, target: program.clone(), program }
    }

    #[test]
    fn a_store_app_has_its_own_name_and_picture() {
        let target = "shell:AppsFolder\\5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App";
        let mut window = running(1, "WhatsApp.Root");
        (window.target, window.window.app.name) = (target.into(), "WhatsApp".into());
        let programs = grouped(vec![window.clone(), window]);
        assert_eq!((programs.len(), programs[0].windows.len()), (1, 2));
        assert_eq!((programs[0].path.as_str(), programs[0].name().as_str()), (target, "WhatsApp"));
        let link = |name: &str, target: &str| Link { name: name.into(), target: target.into(), program: None };
        assert!(programs[0].is_of(&link("Any", target)));
        assert!(programs[0].is_of(&link("WhatsApp", "C:\\pins\\WhatsApp.lnk")));
        assert!(!programs[0].is_of(&link("Other", "C:\\pins\\Other.lnk")));
    }

    #[test]
    fn programs_keep_their_places() {
        let first = grouped(vec![running(1, "Chrome"), running(2, "Code"), running(3, "chrome")]);
        assert_eq!(first.iter().map(|program| program.windows.len()).collect::<Vec<_>>(), [2, 1]);
        let next = grouped(vec![running(5, "Paint"), running(2, "Code"), running(3, "Chrome")]);
        let merged: Vec<_> = merged(&first, next).into_iter().map(|program| program.stem).collect();
        assert_eq!(merged, ["chrome", "code", "paint"]);
    }

    #[test]
    fn a_shortcut_finds_its_program() {
        let programs = grouped(vec![running(1, "Discord")]);
        let link = |name: &str, target: &str| Link { name: name.into(), target: target.into(), program: None };
        assert!(programs[0].is_of(&link("Any", "C:\\x\\discord.exe")));
        assert!(programs[0].is_of(&link("Discord", "shell:AppsFolder\\com.discord")));
        assert!(!programs[0].is_of(&link("Other", "C:\\x\\other.exe")));
    }
}
