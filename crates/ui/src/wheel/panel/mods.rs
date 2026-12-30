use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::super::WheelWindow;
use super::super::control::{Choice, choose, leave_for};
use super::{Panel, rows};
use crate::main_window::Page;
use yncorkit_mods::Start;

const MAX_SHOWN: usize = 7;

impl WheelWindow {
    pub fn mods_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let accent = self.light();
        let main = panel.main.read(cx);
        let heading = rows::heading(main.text("wheel.tool.mods"), None);
        let mods = main.automation.active.iter();
        let mods = mods.filter(|saved| saved.content.start == Start::Wheel).take(MAX_SHOWN);
        let mods: Vec<_> = mods
            .map(|saved| {
                let running = main.automation.is_running(&saved.path);
                let risk = main.text(&format!("risk.{}", saved.content.risk().level.name()));
                (saved.clone(), running, risk)
            })
            .collect();
        let empty = mods.is_empty().then(|| rows::note(main.text("mods.no_wheel_mods")));
        let open = main.text("mods.open_page");
        let (start, running_text) = (main.text("tools.run"), main.text("tools.running"));
        let list = mods.into_iter().enumerate().map(|(index, (saved, running, risk))| {
            let name = SharedString::from(saved.content.name.clone());
            let label = if running { running_text.clone() } else { start.clone() };
            let run = button(("mod", index), ButtonKind::Plain, None, label)
                .when(running, |button| button.opacity(0.5))
                .when(!running, |button| {
                    button.on_click(cx.listener(move |this, _, _, cx| {
                        let saved = saved.clone();
                        this.with_main(cx, move |main, cx| main.start_mod(&saved, Vec::new(), cx));
                        choose(Choice::Nothing, cx);
                    }))
                });
            rows::row(icon!("plugin"), accent, name, risk).child(run)
        });
        let list: Vec<_> = list.collect();
        let open = button("open_mods", ButtonKind::Plain, None, open).on_click(cx.listener(
            |_, _, _, cx| {
                leave_for(Box::new(|main, _, cx| main.go_to(Page::Developer, cx)), cx);
            },
        ));
        rows::card()
            .child(heading)
            .children(list)
            .children(empty)
            .child(div().flex().justify_end().p(px(8.)).child(open))
    }
}
