use super::MainWindow;
use crate::taskbar::settings::{BarStyle, Ready};
use gpui::*;
use std::fs;
use std::path::{Path, PathBuf};
use yncorkit_platform::folders;

const ENDING: &str = "yncorbar";
const LARGEST: u64 = 256 * 1024;

fn read(path: &Path) -> Option<BarStyle> {
    if fs::metadata(path).ok()?.len() > LARGEST {
        return None;
    }
    BarStyle::read(&fs::read_to_string(path).ok()?)
}

impl MainWindow {
    pub fn choose_ready(&mut self, ready: Ready, cx: &mut Context<Self>) {
        self.use_style(ready.style(), cx);
        if ready == Ready::Through {
            self.hide_windows_bar(true, cx);
        }
    }

    pub fn use_style(&mut self, style: BarStyle, cx: &mut Context<Self>) {
        self.bar.changed_at = None;
        self.change_style(|used| *used = style, cx);
        self.bar.changed_at = None;
        self.show_picked(cx);
    }

    pub fn choose_style_named(&mut self, name: &str, cx: &mut Context<Self>) {
        if let Some(ready) = Ready::ALL.iter().find(|ready| ready.name() == name) {
            self.choose_ready(*ready, cx);
        }
    }

    pub fn save_bar_style(&mut self, cx: &mut Context<Self>) {
        let name = self.bar.name.read(cx).text().to_owned();
        if !self.settings.taskbar.save_style(&name) {
            let problem = if name.trim().is_empty() { "taskbar.needs_name" } else { "taskbar.too_many_styles" };
            return self.show_problem(problem, cx);
        }
        self.bar.name.update(cx, |input, cx| input.set_text("", cx));
        self.save_settings(cx);
        self.show_message("taskbar.style_saved", cx);
    }

    pub fn forget_bar_style(&mut self, place: usize, cx: &mut Context<Self>) {
        self.change_bar(
            |bar| {
                if place < bar.saved.len() {
                    bar.saved.remove(place);
                }
            },
            cx,
        );
    }

    pub fn export_style(&mut self, cx: &mut Context<Self>) {
        let Some(content) = self.settings.taskbar.style.written() else {
            return;
        };
        let folder = folders::documents().unwrap_or_else(|_| PathBuf::from("."));
        let answer = cx.prompt_for_new_path(&folder, Some(&format!("YncorKit.{ENDING}")));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = answer.await else {
                return;
            };
            let job = cx.background_spawn(async move { fs::write(path, content).is_ok() });
            let is_written = job.await;
            let _ = this.update(cx, |this, cx| {
                if is_written {
                    this.show_message("taskbar.exported", cx);
                } else {
                    this.show_problem("taskbar.not_exported", cx);
                }
            });
        })
        .detach();
    }

    pub fn import_style(&mut self, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = answer.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let style = cx.background_spawn(async move { read(&path) }).await;
            let _ = this.update(cx, |this, cx| match style {
                Some(style) => this.use_style(style, cx),
                None => this.show_problem("taskbar.not_a_style", cx),
            });
        })
        .detach();
    }
}
