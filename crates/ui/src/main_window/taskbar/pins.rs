use super::MainWindow;
use crate::taskbar::settings::{APPS, Link, MOST_PINS, Pin};
use crate::wheel::Tool;
use gpui::*;
use std::path::Path;
use yncorkit_platform::bar::{App, app_named, installed_apps, link_target};

fn link_of(target: &str) -> Option<Link> {
    if let Some(app) = target.starts_with(APPS).then(|| app_named(target)).flatten() {
        return Some(Link { name: app.name, target: app.target, program: None });
    }
    let path = Path::new(target);
    let mut link = Link::to_file(path)?;
    if path.extension().is_some_and(|kind| kind.eq_ignore_ascii_case("lnk")) {
        link.program = link_target(path).map(|program| program.to_string_lossy().into_owned());
    }
    Some(link)
}

impl MainWindow {
    pub fn change_pins(&mut self, change: impl FnOnce(&mut Vec<Pin>), cx: &mut Context<Self>) {
        self.change_bar(|bar| change(&mut bar.pins), cx);
    }

    pub(super) fn add_pins(&mut self, new: Vec<Pin>, cx: &mut Context<Self>) {
        let is_full = self.settings.taskbar.pins.len() + new.len() > MOST_PINS;
        if is_full {
            return self.show_problem("taskbar.too_many", cx);
        }
        self.change_bar(
            |bar| {
                for pin in new {
                    if !bar.pins.contains(&pin) {
                        bar.pins.push(pin);
                    }
                }
                bar.show_pins();
            },
            cx,
        );
    }

    pub fn pin_files(&mut self, targets: Vec<String>, cx: &mut Context<Self>) {
        let job = cx.background_spawn(async move {
            targets.iter().filter_map(|target| link_of(target)).map(Pin::Link).collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let pins = job.await;
            let _ = this.update(cx, |this, cx| this.add_pins(pins, cx));
        })
        .detach();
    }

    pub fn toggle_tool_pin(&mut self, tool: Tool, cx: &mut Context<Self>) {
        let pin = Pin::Tool(tool);
        if self.settings.taskbar.pins.contains(&pin) {
            self.change_pins(|pins| pins.retain(|known| *known != pin), cx);
        } else {
            self.add_pins(vec![pin], cx);
        }
    }

    pub fn pin_app(&mut self, app: &App, cx: &mut Context<Self>) {
        let link = Link { name: app.name.clone(), target: app.target.clone(), program: None };
        self.add_pins(vec![Pin::Link(link)], cx);
    }

    pub fn pin_site(&mut self, cx: &mut Context<Self>) {
        let Some(link) = Link::to_site(self.bar.site.read(cx).text()) else {
            return self.show_problem("taskbar.not_a_site", cx);
        };
        self.bar.site.update(cx, |input, cx| input.set_text("", cx));
        self.add_pins(vec![Pin::Link(link)], cx);
    }

    pub fn choose_pin_files(&mut self, folders: bool, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: !folders,
            directories: folders,
            multiple: true,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = answer.await {
                let paths = paths.iter().map(|path| path.to_string_lossy().into_owned()).collect();
                let _ = this.update(cx, |this, cx| this.pin_files(paths, cx));
            }
        })
        .detach();
    }

    pub fn toggle_apps(&mut self, cx: &mut Context<Self>) {
        self.bar.shows_apps = !self.bar.shows_apps;
        if self.bar.shows_apps && self.bar.apps.is_none() {
            let job = cx.background_spawn(async { installed_apps() });
            self.bar._reading = Some(cx.spawn(async move |this, cx| {
                let apps = job.await;
                let _ = this.update(cx, |this, cx| {
                    this.bar.apps = Some(apps);
                    cx.notify();
                });
            }));
        }
        cx.notify();
    }
}
