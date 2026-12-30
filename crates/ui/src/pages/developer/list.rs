use crate::main_window::MainWindow;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_mods::{Mod, Piece, Start, examples};

impl MainWindow {
    pub fn mod_list(&self, cx: &mut Context<Self>) -> Div {
        let mut own = Vec::new();
        for (index, saved) in self.developer.saved.iter().enumerate() {
            let [open, remove, toggle, run] = [(); 4].map(|()| saved.clone());
            let running = self.automation.is_running(&saved.path);
            let name = if saved.active { "mods.turn_off" } else { "mods.turn_on" };
            let kind = if saved.active { ButtonKind::Plain } else { ButtonKind::Accent };
            let toggle = button(("toggle_mod", index), kind, None, self.text(name)).on_click(
                cx.listener(move |this, _, window, cx| this.toggle_mod(&toggle, window, cx)),
            );
            let by_hand = matches!(saved.content.start, Start::Wheel | Start::Shortcut { .. });
            let run = (saved.active && by_hand && !running).then(|| {
                button(("run_mod", index), ButtonKind::Accent, None, self.text("tools.run"))
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.start_mod(&run, Vec::new(), cx)),
                    )
            });
            let state = if running { Some("tools.running") } else { saved.active.then_some("mods.is_on") };
            let state = state.map(|name| badge(good_color(), None, self.text(name)));
            let open = button(("open_mod", index), ButtonKind::Plain, None, self.text("mods.edit"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_mod(Some((open.content.clone(), Some(open.path.clone()))), cx);
                }));
            let remove =
                button(("remove_mod", index), ButtonKind::Plain, None, self.text("mods.remove"))
                    .on_click(cx.listener(move |this, _, _, cx| this.remove_mod(&remove, cx)));
            let row = self.mod_row(&saved.content, index == 0).children(state).children(run);
            own.push(row.child(toggle).child(open).child(remove));
        }
        let none = own.is_empty().then(|| muted(13.).child(self.text("mods.no_mods")));
        let while_open = muted(12.5).child(self.text("mods.while_open"));
        let mut ready = Vec::new();
        let made = examples(|name| self.text(name).to_string());
        for (index, example) in made.into_iter().enumerate() {
            let row = self.mod_row(&example, index == 0);
            let open = button(("example", index), ButtonKind::Plain, None, self.text("tools.open"))
                .on_click(
                    cx.listener(move |this, _, _, cx| this.open_mod(Some((example.clone(), None)), cx)),
                );
            ready.push(row.child(open));
        }
        let group = |name, rows: Vec<Div>| {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(title(15., self.text(name)))
                .when(!rows.is_empty(), |group| group.child(panel().children(rows)))
        };
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(16.))
            .children(self.last_run(cx))
            .child(group("mods.own", own).children(none).child(while_open))
            .child(group("mods.examples", ready))
    }

    fn last_run(&self, cx: &mut Context<Self>) -> Option<Div> {
        let last = self.automation.last.as_ref()?;
        let text = self.counted_text("mods.last_run", last.moved.len());
        let text = SharedString::from(text.replace("{name}", &last.name));
        let undo = button("undo_run", ButtonKind::Plain, None, self.text("mods.undo_run"))
            .on_click(cx.listener(|this, _, _, cx| this.undo_last_mod(cx)));
        Some(
            panel()
                .flex()
                .items_center()
                .gap(px(12.))
                .px(px(18.))
                .py(px(8.))
                .child(div().flex_1().min_w_0().text_size(font_size(13.5)).child(text))
                .child(undo),
        )
    }

    fn mod_row(&self, made: &Mod, first: bool) -> Div {
        let start = self.piece_text(Piece::from(made.start));
        list_row(first)
            .child(icon!("plugin").flex_shrink_0().size(px(20.)).text_color(rgb(highlight_color())))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(title(14., made.name.clone().into()).truncate())
                    .child(muted(12.5).child(start)),
            )
            .child(self.risk_badge(made.risk().level))
    }
}
