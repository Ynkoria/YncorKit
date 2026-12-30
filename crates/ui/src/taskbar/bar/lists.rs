use super::Bar;
use super::launch::Program;
use super::menu::{Row, Sign};
use crate::style::icon;
use crate::taskbar::link::Wish;
use crate::taskbar::settings::{Link, Pin, Ready, Space};
use gpui::*;
use yncorkit_platform::bar::show_windows_bar;
use yncorkit_platform::shell::{open, system_folder};

const TASK_MANAGER: &str = "Taskmgr.exe";
const LIST_ICON: f32 = 18.;

impl Bar {
    pub fn bar_rows(&self) -> Vec<Row> {
        let wish = |icon: fn() -> Svg, name: &str, wish: Wish| {
            Row::new(Sign::Icon(icon), self.text(name), move |bar, _| bar.wish(wish.clone()))
        };
        let mut rows = vec![
            wish(|| icon!("sliders"), "taskbar.open_settings", Wish::OpenSettings),
            Row::new(Sign::Icon(|| icon!("palette")), self.text("taskbar.ready_styles"), |bar, cx| {
                let rows = bar.style_rows();
                bar.open_menu(rows, bar.menu_at, cx);
            }),
            wish(|| icon!("window"), "taskbar.open_app", Wish::OpenApp),
            Row::new(Sign::Icon(|| icon!("chip")), self.text("taskbar.task_manager"), |_, cx| {
                let program = system_folder().join(TASK_MANAGER).to_string_lossy().into_owned();
                cx.background_spawn(async move { open(&program, None) }).detach();
            }),
            Row::Line,
            wish(|| icon!("close"), "taskbar.close_bar", Wish::Close),
        ];
        if self.look.settings.hides_windows {
            let text = self.text("taskbar.show_windows");
            rows.insert(0, Row::new(Sign::Icon(|| icon!("up")), text, |_, _| show_windows_bar()));
        }
        rows
    }

    fn style_rows(&self) -> Vec<Row> {
        let ready = Ready::ALL.iter().map(|ready| {
            let name = self.text(&format!("taskbar.ready.{}", ready.name()));
            Row::new(Sign::None, name, |bar, _| bar.wish(Wish::Style(ready.name().to_owned())))
        });
        [Row::Heading(self.text("taskbar.ready_styles"))].into_iter().chain(ready).collect()
    }

    pub fn every_app_rows(&mut self, cx: &mut Context<Self>) -> Vec<Row> {
        let programs = self.programs.clone();
        let rows = programs.into_iter().map(|program| {
            let picture = self.picture(&program.path, LIST_ICON, cx);
            Row::new(Sign::Picture(picture), program.name(), move |bar, cx| bar.show_program(&program, cx))
        });
        rows.collect()
    }

    fn above_row(&self, program: &Program) -> Option<Row> {
        let settings = &self.look.settings;
        if settings.style.behavior.space != Space::Float {
            return None;
        }
        let stem = program.stem.clone();
        let (icon, name): (fn() -> Svg, _) = if settings.above.contains(&stem) {
            (|| icon!("check"), "taskbar.above.ends")
        } else {
            (|| icon!("up"), "taskbar.above.end")
        };
        Some(Row::new(Sign::Icon(icon), self.text(name), move |bar, _| bar.wish(Wish::Above(stem.clone()))))
    }

    pub fn window_rows(&mut self, program: &Program, cx: &mut Context<Self>) -> Vec<Row> {
        let picture = self.picture(&program.path, LIST_ICON, cx);
        let is_hidden = self.look.is_streaming;
        let rows = program.windows.iter().map(|running| {
            let handle = running.window.handle;
            let title = if is_hidden { running.window.app.name.clone() } else { running.window.title.clone() };
            Row::new(Sign::Picture(picture.clone()), title, move |bar, _| bar.show_window(handle))
                .closing(handle)
        });
        rows.collect()
    }

    pub fn pin_rows(&mut self, place: usize, cx: &mut Context<Self>) -> Vec<Row> {
        let Some(pin) = self.look.settings.pins.get(place).cloned() else {
            return Vec::new();
        };
        let mut rows = Vec::new();
        if let Pin::Link(link) = &pin {
            let folder = (!link.is_site() && !link.is_app()).then(|| link.target.clone());
            rows.extend(self.link_rows(link, folder, cx));
        }
        rows.push(Row::new(Sign::Icon(|| icon!("trash")), self.text("taskbar.unpin"), move |bar, _| {
            bar.wish(Wish::Remove(place));
        }));
        rows.push(Row::Line);
        rows.extend(self.bar_rows());
        rows
    }

    pub fn windows_rows(&mut self, link: &Link, cx: &mut Context<Self>) -> Vec<Row> {
        let mut rows = self.link_rows(link, link.program.clone(), cx);
        rows.push(Row::Line);
        rows.extend(self.bar_rows());
        rows
    }

    fn link_rows(&mut self, link: &Link, folder: Option<String>, cx: &mut Context<Self>) -> Vec<Row> {
        let mut rows = vec![Row::Heading(link.name.clone().into())];
        if let Some(program) = self.program_of(link).cloned() {
            rows.extend(self.window_rows(&program, cx));
            rows.push(Row::Line);
            rows.extend(self.above_row(&program));
            rows.push(self.close_row(program));
        }
        let new = link.clone();
        rows.push(Row::new(Sign::Icon(|| icon!("add")), self.text("taskbar.open_new"), move |bar, cx| {
            bar.open_link(&new, cx);
        }));
        rows.extend(folder.map(|folder| {
            let text = self.text("taskbar.open_folder");
            Row::new(Sign::Icon(|| icon!("folder")), text, move |bar, cx| bar.open_folder_of(&folder, cx))
        }));
        rows
    }

    fn close_row(&self, program: Program) -> Row {
        let name = if program.windows.len() > 1 { "taskbar.close_windows" } else { "taskbar.close_window" };
        Row::new(Sign::Icon(|| icon!("close")), self.text(name), move |bar, _| bar.close_windows(&program))
    }

    pub fn app_rows(&mut self, program: &Program, cx: &mut Context<Self>) -> Vec<Row> {
        let mut rows = vec![Row::Heading(program.name().into())];
        rows.extend(self.window_rows(program, cx));
        rows.push(Row::Line);
        let path = program.path.clone();
        rows.push(Row::new(Sign::Icon(|| icon!("pin")), self.text("taskbar.pin"), move |bar, _| {
            bar.wish(Wish::Pin(vec![path.clone()]));
        }));
        rows.extend(self.above_row(program));
        rows.push(self.close_row(program.clone()));
        rows.push(Row::Line);
        rows.extend(self.bar_rows());
        rows
    }

    pub fn group_rows(&mut self, place: usize, cx: &mut Context<Self>) -> Vec<Row> {
        let Some(Pin::Group(group)) = self.look.settings.pins.get(place).cloned() else {
            return Vec::new();
        };
        let mut rows = vec![Row::Heading(group.name.into())];
        for link in group.links {
            let sign = self.sign_of(&link, cx);
            let name = link.name.clone();
            rows.push(Row::new(sign, name, move |bar, cx| bar.open_or_show(&link, cx)));
        }
        rows
    }

    fn sign_of(&mut self, link: &Link, cx: &mut Context<Self>) -> Sign {
        if link.is_site() {
            return Sign::Icon(|| icon!("globe"));
        }
        Sign::Picture(self.picture(&link.target, LIST_ICON, cx))
    }

    pub fn open_or_show(&mut self, link: &Link, cx: &mut Context<Self>) {
        match self.program_of(link).cloned() {
            Some(program) => match program.windows.as_slice() {
                [only] => self.press_window(only.window.handle),
                _ => {
                    let rows = self.window_rows(&program, cx);
                    self.open_menu(rows, self.menu_at, cx);
                }
            },
            None => self.open_link(link, cx),
        }
    }
}
