use crate::language::format_date;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::super::WheelWindow;
use super::{Panel, Tool, rows};
use yncorkit_notebook::notes;

const MAX_SHOWN: usize = 4;

struct Entry {
    date: String,
    time: String,
    text: SharedString,
}

#[derive(Default)]
pub struct RecentNotes {
    list: Vec<Entry>,
    copied: Option<usize>,
    _reading: Option<Task<()>>,
}

impl RecentNotes {
    pub fn start(cx: &mut Context<WheelWindow>) -> Self {
        let job = cx.background_spawn(async { newest() });
        let reading = cx.spawn(async move |this, cx| {
            let list = job.await;
            let _ = this.update(cx, |this, cx| {
                if let Some(panel) = &mut this.panel {
                    panel.recent_notes.list = list;
                    cx.notify();
                }
            });
        });
        Self { _reading: Some(reading), ..Self::default() }
    }
}

fn newest() -> Vec<Entry> {
    let days = notes().unwrap_or_default();
    let entries = days.into_iter().flat_map(|day| {
        let date = day.date;
        day.notes.into_iter().map(move |note| Entry {
            date: date.clone(),
            time: note.time,
            text: note.text.into(),
        })
    });
    let mut entries: Vec<_> = entries.collect();
    entries.sort_by(|first, second| (&second.date, &second.time).cmp(&(&first.date, &first.time)));
    entries.truncate(MAX_SHOWN);
    entries
}

impl WheelWindow {
    pub fn recent_notes_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Option<Div> {
        let main = panel.main.read(cx);
        let notes = &panel.recent_notes;
        if panel.tool != Tool::QuickNote || notes.list.is_empty() || main.streaming() {
            return None;
        }
        let copied = main.text("wheel.copied");
        let heading = rows::heading(main.text("wheel.recent_notes"), None).min_h(px(44.));
        let list: Vec<_> = notes
            .list
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                let when = if notes.copied == Some(index) {
                    copied.clone()
                } else {
                    format!("{} {}", format_date(&main.translation, &entry.date), entry.time).into()
                };
                (index, entry.text.clone(), when)
            })
            .collect();
        let list = list.into_iter().map(|(index, text, when)| {
            let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
            rows::line()
                .id(("recent_note", index))
                .role(Role::Button)
                .aria_label(line.clone())
                .tab_index(0)
                .h(px(40.))
                .cursor_pointer()
                .hover(|style| style.bg(shade(0x24)))
                .focus_visible(|style| style.border_color(rgb(highlight_color())))
                .child(icon!("note").flex_shrink_0().size(px(16.)).text_color(rgb(self.light())))
                .child(div().flex_1().min_w_0().text_size(font_size(13.5)).truncate().child(line))
                .child(rows::faint(12.).flex_shrink_0().child(when))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
                    if let Some(panel) = &mut this.panel {
                        panel.recent_notes.copied = Some(index);
                    }
                    cx.notify();
                }))
        });
        Some(rows::card().pb(px(5.)).child(heading).children(list))
    }
}
