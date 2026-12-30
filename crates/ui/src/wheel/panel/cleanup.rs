use crate::language::format_size;
use crate::main_window::Page;
use crate::style::*;
use gpui::*;
use super::super::WheelWindow;
use super::{Panel, rows};
use yncorkit_plugins::cleanup::Amount;

const MAX_SHOWN: usize = 5;

impl WheelWindow {
    pub fn cleanup_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let color = self.light();
        let main = panel.main.read(cx);
        let title_text = main.text("wheel.tool.cleanup");
        let note = main.text("cleanup.only_on_page");
        let open = main.text("performance.open_cleanup");
        let Some(cleanup) = &main.cleanup else {
            let texts = main.text("shortcut.cleaning.description");
            let open = self.open_page("panel_cleanup", open, Page::Cleanup, cx);
            return rows::card().child(rows::heading(title_text, Some(texts)).child(open));
        };
        let is_scanning = cleanup.is_scanning();
        let state = if cleanup.cleaning.is_some() {
            main.text("tools.running")
        } else if is_scanning {
            main.text("cleanup.scanning")
        } else {
            let total = Amount { files: cleanup.total.files(), bytes: cleanup.total.bytes() };
            let amount = main.amount_text(total);
            main.text("cleanup.selected").replace("{amount}", &amount).into()
        };
        let mut found: Vec<_> = cleanup
            .plugin
            .cleanup
            .category
            .iter()
            .zip(&cleanup.found)
            .filter(|(category, found)| !category.place.needs_administrator() && found.amount.bytes > 0)
            .collect();
        found.sort_by_key(|(_, found)| std::cmp::Reverse(found.amount.bytes));
        let largest = found.first().map_or(1, |(_, found)| found.amount.bytes) as f32;
        let list: Vec<_> = found
            .into_iter()
            .take(MAX_SHOWN)
            .map(|(category, found)| {
                let name = main.plugin_text(&cleanup.plugin, &format!("category.{}.title", category.name));
                let size = format_size(&main.translation, found.amount.bytes);
                let part = found.amount.bytes as f32 / largest;
                rows::measured(icon!("clean"), color, name, size.into(), part)
            })
            .collect();
        let empty = (list.is_empty() && !is_scanning).then(|| rows::note(main.text("cleanup.nothing_found")));
        let open = self.open_page("panel_cleanup", open, Page::Cleanup, cx);
        rows::card()
            .child(rows::heading(title_text, Some(state)).child(open))
            .children(list)
            .children(empty)
            .child(rows::note(note))
    }
}
