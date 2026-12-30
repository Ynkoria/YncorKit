use crate::feature::Feature;
use crate::main_window::{MainWindow, PluginMessage};
use crate::style::*;
use gpui::*;
use yncorkit_plugins::{EXTENSION, Plugin};

impl MainWindow {
    pub fn plugins(&self, cx: &mut Context<Self>) -> Div {
        let rows: Vec<_> = self
            .plugins
            .iter()
            .enumerate()
            .map(|(index, plugin)| self.plugin_row(plugin, index == 0, cx))
            .collect();
        let features = Feature::ALL.map(|feature| self.feature_row(feature, rows.is_empty(), cx));
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(8.))
            .child(title(15., self.text("plugins.title")))
            .child(panel().children(rows).children(features).child(self.add_row(cx)))
    }

    fn plugin_row(&self, plugin: &Plugin, first: bool, cx: &mut Context<Self>) -> Div {
        let origin = if plugin.built_in { "plugins.built_in" } else { "plugins.added" };
        let version = plugin.manifest.version.to_string();
        let details = self.text(origin).replace("{version}", &version);
        let remove = (!plugin.built_in).then(|| {
            let id = plugin.manifest.id.clone();
            button("remove_plugin", ButtonKind::Plain, None, self.text("plugins.remove"))
                .on_click(cx.listener(move |this, _, _, cx| this.remove_plugin(&id, cx)))
        });
        list_row(first)
            .child(svg().data(&plugin.icon).size(px(20.)).text_color(rgb(highlight_color())))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(title(14.5, self.plugin_text(plugin, "title")))
                    .child(muted(12.5).child(details)),
            )
            .children(remove)
    }

    fn feature_row(&self, feature: Feature, first: bool, cx: &mut Context<Self>) -> Div {
        let name = format!("plugins.{}", feature.name());
        let (heading, is_on) = (self.text(&name), self.has(feature));
        list_row(first && feature == Feature::ALL[0])
            .child(feature.icon().size(px(20.)).text_color(rgb(highlight_color())))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(title(14.5, heading.clone()))
                    .child(muted(12.5).child(self.text(&format!("{name}_description")))),
            )
            .child(
                switch(feature.name(), is_on, heading)
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_feature(feature, cx))),
            )
    }

    fn add_row(&self, cx: &mut Context<Self>) -> Div {
        let message = self.plugin_message.map(|message| {
            let (name, color) = match message {
                PluginMessage::Installed => ("installed", good_color()),
                PluginMessage::Removed => ("removed", good_color()),
                PluginMessage::Failed(error) => (error.name(), alert_color()),
            };
            div()
                .text_size(font_size(12.5))
                .text_color(rgb(color))
                .child(self.text(&format!("plugins.{name}")))
        });
        let choose = button("add_plugin", ButtonKind::Plain, None, self.text("plugins.choose"))
            .on_click(cx.listener(|this, _, window, cx| this.choose_plugin_file(window, cx)));
        list_row(false)
            .child(icon!("plugin").size(px(20.)).text_color(rgb(highlight_color())))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(title(14.5, self.text("plugins.add")))
                    .child(muted(12.5).child(self.plugin_hint()))
                    .children(message),
            )
            .child(choose)
    }

    fn plugin_hint(&self) -> SharedString {
        self.text("plugins.add_description").replace("{extension}", EXTENSION).into()
    }
}
