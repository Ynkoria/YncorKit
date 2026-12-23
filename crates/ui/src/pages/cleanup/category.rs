use crate::language::format_size;
use crate::main_window::{Cleanup, Found, MainWindow};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_plugins::cleanup::{Category, Risk};

impl MainWindow {
    pub fn category_row(
        &self,
        cleanup: &Cleanup,
        index: usize,
        category: &Category,
        found: &Found,
        cx: &mut Context<Self>,
    ) -> Div {
        let text = |area: &str| {
            self.plugin_text(&cleanup.plugin, &format!("category.{}.{area}", category.name))
        };
        let administrator = category.place.needs_administrator();
        let available = !administrator && found.amount.files > 0;
        let expanded = cleanup.expanded == Some(index);
        let selected = found.selected && available;
        let mark = checkbox(("category", index), selected, text("title"))
            .flex_1()
            .min_w_0()
            .text_size(font_size(13.5))
            .when(!available, |mark| mark.opacity(0.5).tab_stop(false))
            .when(available, |mark| {
                mark.on_click(cx.listener(move |this, _, _, cx| {
                    this.change_cleanup(cx, |cleanup| {
                        if let Some(found) = cleanup.found.get_mut(index) {
                            found.selected = !found.selected;
                        }
                    });
                }))
            });
        let effect = if administrator {
            muted(12.).text_color(rgb(alert_color())).child(self.text("cleanup.administrator"))
        } else {
            muted(12.).child(text("effect"))
        };
        div()
            .px(px(8.))
            .py(px(6.))
            .border_t_1()
            .border_color(line_color())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(mark)
                    .children(category.risk.map(|risk| self.risk_badge(risk)))
                    .child(muted(12.5).flex_shrink_0().child(self.size_text(found)))
                    .child(self.expand_button(index, found, expanded, cx)),
            )
            .child(effect.pl(px(35.)).pr(px(8.)))
            .when(expanded, |row| row.children(self.file_list(index, found, cx)))
    }

    fn size_text(&self, found: &Found) -> SharedString {
        match &found.contents {
            None => self.text("cleanup.measuring"),
            Some(_) if found.amount.files == 0 => self.text("cleanup.empty"),
            Some(_) => format_size(&self.translation, found.amount.bytes).into(),
        }
    }

    fn risk_badge(&self, risk: Risk) -> Div {
        let (name, color) = match risk {
            Risk::Low => ("cleanup.low_risk", good_color()),
            Risk::Medium => ("cleanup.medium_risk", alert_color()),
        };
        badge(color, None, self.text(name)).h(px(20.)).px(px(7.)).text_size(font_size(11.))
    }

    fn expand_button(
        &self,
        index: usize,
        found: &Found,
        expanded: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let available = found.contents.as_ref().is_some_and(|contents| contents.listed() > 0);
        let icon = if expanded { icon!("up") } else { icon!("down") };
        let name = if expanded { "cleanup.hide_files" } else { "cleanup.show_files" };
        div()
            .id(("files", index))
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .size(px(24.))
            .rounded(corner_size(5.))
            .border_1()
            .border_color(transparent_black())
            .when(available, |button| {
                button
                    .role(Role::Button)
                    .aria_label(self.text(name))
                    .tab_index(0)
                    .cursor_pointer()
                    .hover(|style| style.bg(shade(0x1c)))
                    .focus_visible(|style| style.border_color(rgb(accent_color())))
                    .child(icon.size(px(16.)).text_color(rgb(muted_color())))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.change_cleanup(cx, |cleanup| {
                            cleanup.expanded = (!expanded).then_some(index);
                        });
                    }))
            })
    }
}
