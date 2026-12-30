use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::super::WheelWindow;
use super::super::control::{Choice, choose};
use super::{Panel, rows};
use yncorkit_colors::Color;

const MAX_SHOWN: usize = 200;

impl WheelWindow {
    pub fn copies_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let heading = main.text("wheel.tool.clipboard");
        if !main.settings.tools.clipboard_history {
            let turn_on = button("keep_copies", ButtonKind::Accent, None, main.text("clipboard.turn_on"));
            return rows::card()
                .child(rows::heading(heading, None))
                .child(rows::note(main.text("clipboard.off")))
                .child(div().flex().px(px(16.)).pb(px(14.)).child(turn_on.on_click(cx.listener(
                    |this, _, _, cx| {
                        this.with_main(cx, |main, cx| {
                            main.change_tools(|tools| tools.clipboard_history = true, cx);
                        });
                    },
                ))));
        }
        let copies = main.copies.list().to_vec();
        let is_hidden = main.streaming();
        let note = main.text("clipboard.note");
        let remove = main.text("clipboard.remove");
        let empty = match (is_hidden, copies.is_empty()) {
            (true, _) => Some(main.text("privacy.hidden_while_streaming")),
            (_, true) => Some(main.text("clipboard.empty")),
            _ => None,
        };
        let clear = main.text("clipboard.clear");
        let clear = (!copies.is_empty()).then(|| {
            button("clear_copies", ButtonKind::Plain, None, clear).on_click(cx.listener(
                |this, _, _, cx| this.with_main(cx, |main, cx| main.clear_copies(cx)),
            ))
        });
        let shown = if is_hidden { Vec::new() } else { copies };
        let list: Vec<_> = shown
            .into_iter()
            .enumerate()
            .map(|(index, text)| {
                let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
                let words = SharedString::from(words.chars().take(MAX_SHOWN).collect::<String>());
                let removed = text.clone();
                let remove = rows::small_button(("forget_copy", index), icon!("close"), remove.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.with_main(cx, |main, cx| main.remove_copy(&removed, cx));
                    }));
                rows::line()
                    .id(("copy", index))
                    .role(Role::Button)
                    .aria_label(words.clone())
                    .tab_index(0)
                    .h(px(40.))
                    .cursor_pointer()
                    .hover(|style| style.bg(shade(0x24)))
                    .focus_visible(|style| style.border_color(rgb(highlight_color())))
                    .child(kind_mark(&text, self.light()))
                    .child(div().flex_1().min_w_0().text_size(font_size(13.5)).truncate().child(words))
                    .child(remove)
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
                        choose(Choice::Nothing, cx);
                    }))
            })
            .collect();
        rows::card()
            .max_h_full()
            .min_h_0()
            .child(rows::heading(heading, Some(note)).children(clear))
            .child(
                div()
                    .id("copies")
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .pb(px(5.))
                    .overflow_y_scroll()
                    .children(list),
            )
            .children(empty.map(rows::note))
    }
}

fn kind_mark(text: &str, color: u32) -> AnyElement {
    let text = text.trim();
    if let Some(copied) = Color::parse(text).filter(|_| text.starts_with('#')) {
        return div()
            .flex_shrink_0()
            .size(px(16.))
            .rounded(corner_size(4.))
            .border_1()
            .border_color(shade(0x50))
            .bg(rgb(copied.number()))
            .into_any_element();
    }
    let icon = if text.starts_with("https://") || text.starts_with("http://") {
        icon!("globe")
    } else if text.contains(|letter: char| letter.is_ascii_digit()) && !text.contains(char::is_alphabetic) {
        icon!("calculator")
    } else {
        icon!("document")
    };
    icon.flex_shrink_0().size(px(16.)).text_color(rgb(color)).into_any_element()
}
