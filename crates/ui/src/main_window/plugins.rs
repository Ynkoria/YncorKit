use crate::language::Translation;
use crate::style::*;
use gpui::*;
use std::path::PathBuf;
use std::sync::Arc;
use super::{Dialog, MainWindow, Page};
use yncorkit_plugins::{Error, Plugin, self};

#[derive(Clone, Copy, PartialEq)]
pub enum PluginMessage {
    Installed,
    Removed,
    Failed(Error),
}

impl MainWindow {
    pub fn load_plugins(&mut self) {
        let plugins =
            if self.is_safe() { yncorkit_plugins::built_in() } else { yncorkit_plugins::load_all() };
        self.plugins = plugins.into_iter().map(Arc::new).collect();
        self.translation = Translation::new(self.translation.selected);
        self.translation.add_plugins(&self.plugins);
    }

    pub fn plugin_text(&self, plugin: &Plugin, name: &str) -> SharedString {
        self.text(&format!("plugin.{}.{name}", plugin.manifest.id))
    }

    pub fn choose_plugin_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = answer.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update_in(cx, |this, window, cx| this.open_plugin(path, window, cx));
            }
        })
        .detach();
    }

    pub fn open_plugin(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.go_to(Page::Settings, cx);
        let job = cx.background_spawn(async move { yncorkit_plugins::open(&path) });
        cx.spawn_in(window, async move |this, cx| {
            let result = job.await;
            let _ = this.update_in(cx, |this, window, cx| match result {
                Ok((plugin, content)) => {
                    let dialog = Dialog::Plugin {
                        plugin: Arc::new(plugin),
                        content: Arc::new(content),
                    };
                    this.open_dialog(dialog, window, cx);
                }
                Err(error) => this.show_plugin_message(PluginMessage::Failed(error), cx),
            });
        })
        .detach();
    }

    pub fn plugin_summary(&self, plugin: &Arc<Plugin>) -> SharedString {
        let mut translation = Translation::new(self.translation.selected);
        translation.add_plugins(std::slice::from_ref(plugin));
        let id = &plugin.manifest.id;
        let places: Vec<_> = plugin
            .manifest
            .places
            .iter()
            .map(|place| self.text(&format!("place.{}", place.name())).to_string())
            .collect();
        let name = translation.get(&format!("plugin.{id}.title"));
        let description = translation.get(&format!("plugin.{id}.description"));
        let places = self.text("plugins.places").replace("{places}", &places.join(", "));
        format!("{name} {}\n{description}\n{places}", plugin.manifest.version).into()
    }

    pub fn install_button(&self, content: Arc<Vec<u8>>, cx: &mut Context<Self>) -> Stateful<Div> {
        button("install", ButtonKind::Accent, None, self.text("plugins.install")).on_click(
            cx.listener(move |this, _, _, cx| {
                this.close_dialog(cx);
                let message = match yncorkit_plugins::install(&content) {
                    Ok(()) => PluginMessage::Installed,
                    Err(error) => PluginMessage::Failed(error),
                };
                this.load_plugins();
                this.show_plugin_message(message, cx);
            }),
        )
    }

    pub fn remove_plugin(&mut self, id: &str, cx: &mut Context<Self>) {
        let message = match yncorkit_plugins::remove(id) {
            Ok(()) => PluginMessage::Removed,
            Err(_) => PluginMessage::Failed(Error::Unreadable),
        };
        self.load_plugins();
        self.show_plugin_message(message, cx);
    }

    fn show_plugin_message(&mut self, message: PluginMessage, cx: &mut Context<Self>) {
        self.plugin_message = Some(message);
        cx.notify();
    }
}
