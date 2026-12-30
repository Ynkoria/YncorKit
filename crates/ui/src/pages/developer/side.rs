use crate::main_window::MainWindow;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_mods::{Effect, Preview};
use yncorkit_risk::{Level, ModRisk};

const SCALE: [(f32, Level); 3] = [(20., Level::Low), (40., Level::Medium), (40., Level::High)];

fn level_color(level: Level) -> u32 {
    match level {
        Level::Low => good_color(),
        Level::Medium => caution_color(),
        Level::High | Level::Forbidden => alert_color(),
    }
}

impl MainWindow {
    pub fn mod_side(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("mod_side")
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w(px(256.))
            .gap(px(12.))
            .overflow_y_scroll()
            .child(self.mod_score(&self.developer.draft.risk()))
            .child(self.trial_panel(cx))
    }

    fn mod_score(&self, risk: &ModRisk) -> Div {
        let color = level_color(risk.level);
        let score = div()
            .flex()
            .items_end()
            .gap(px(6.))
            .child(
                div()
                    .text_size(font_size(36.))
                    .line_height(px(40.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(color))
                    .child(risk.score.to_string()),
            )
            .child(muted(12.5).pb(px(4.)).child("/ 100"))
            .child(div().flex_1())
            .child(self.risk_badge(risk.level));
        let parts = SCALE.map(|(width, level)| {
            div().h_full().w(relative(width / 100.)).bg(rgb(level_color(level)))
        });
        let mark = div()
            .absolute()
            .top(px(-3.))
            .left(relative(risk.score as f32 / 100.))
            .ml(px(-6.))
            .size(px(12.))
            .rounded_full()
            .border_2()
            .border_color(rgb(surface_color()))
            .bg(rgb(text_color()));
        let scale = div()
            .relative()
            .mx(px(6.))
            .h(px(6.))
            .child(div().flex().size_full().rounded_full().overflow_hidden().children(parts))
            .child(mark);
        let highest = risk
            .highest
            .map(|operation| (self.operation_text(operation), operation.points()));
        let automatic =
            (risk.automatic > 0).then(|| (self.text("mods.runs_by_itself"), risk.automatic));
        let others = highest.is_some().then(|| (self.text("mods.other_steps"), risk.others));
        let is_first = highest.is_some();
        let rows = [highest, automatic, others].into_iter().flatten().enumerate();
        let rows = rows.map(|(index, (text, points))| {
            let sign = if index == 0 { "" } else { "+" };
            div()
                .flex()
                .gap(px(8.))
                .py(px(5.))
                .border_t_1()
                .border_color(line_color())
                .text_size(font_size(12.5))
                .child(div().flex_1().min_w_0().child(text))
                .child(format!("{sign}{points}"))
        });
        let calm = (!is_first).then(|| muted(12.5).child(self.text("mods.no_risk")));
        panel()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(10.))
            .p(px(16.))
            .child(title(13.5, self.text("mods.score")))
            .child(score)
            .child(scale)
            .child(div().flex().flex_col().children(rows).children(calm))
    }

    fn trial_panel(&self, cx: &mut Context<Self>) -> Div {
        let draft = &self.developer.draft;
        let unfinished = draft.unfinished();
        let is_ready = unfinished == 0 && !draft.steps.is_empty() && !self.developer.is_trying();
        let text = if self.developer.is_trying() { "mods.trying" } else { "mods.try" };
        let attempt = button("try_mod", ButtonKind::Plain, None, self.text(text));
        let attempt = if is_ready {
            attempt.on_click(cx.listener(|this, _, _, cx| this.try_mod(cx)))
        } else {
            attempt.opacity(0.45).tab_stop(false)
        };
        let save = button("save_mod", ButtonKind::Accent, None, self.text("mods.save"))
            .on_click(cx.listener(|this, _, _, cx| this.save_mod(cx)));
        let missing = (unfinished > 0).then(|| {
            div()
                .text_size(font_size(12.5))
                .text_color(rgb(caution_color()))
                .child(self.counted_text("mods.unfinished", unfinished))
        });
        panel()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(10.))
            .p(px(16.))
            .child(title(13.5, self.text("mods.try_first")))
            .child(muted(12.5).child(self.text("mods.try_description")))
            .children(missing)
            .child(attempt)
            .child(save)
            .children(self.developer.preview.as_ref().map(|preview| self.trial_result(preview)))
    }

    fn trial_result(&self, preview: &Preview) -> Div {
        let line = |text: SharedString| div().text_size(font_size(12.5)).child(text);
        let files = preview.files.map(|count| {
            muted(12.5).child(self.counted_text("mods.files_checked", count))
        });
        let effects = preview.effects.iter().map(|(effect, count)| {
            line(self.effect_text(effect, *count))
                .pt(px(6.))
                .border_t_1()
                .border_color(line_color())
        });
        let nothing = preview.effects.is_empty().then(|| line(self.text("mods.nothing_happens")));
        let cut = preview.was_cut.then(|| muted(12.).child(self.text("mods.was_cut")));
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(title(13., self.text("mods.result")))
            .children(files)
            .children(effects)
            .children(nothing)
            .children(cut)
    }

    fn effect_text(&self, effect: &Effect, count: usize) -> SharedString {
        let (name, value) = match effect {
            Effect::MoveFile(folder) => ("move_file", self.folder_text(*folder)),
            Effect::CopyFile(folder) => ("copy_file", self.folder_text(*folder)),
            Effect::RenameFile(before) => ("rename_file", before.clone().into()),
            Effect::RecycleFile => ("recycle_file", SharedString::default()),
            Effect::NameTaken => ("name_taken", SharedString::default()),
            Effect::Notify(text) => ("notify", text.clone().into()),
            Effect::Note(text) => ("note", text.clone().into()),
            Effect::CopyText(text) => ("copy_text", text.clone().into()),
            Effect::OpenFolder(folder) => ("open_folder", self.folder_text(*folder)),
            Effect::OpenPage(address) => ("open_page", address.clone().into()),
            Effect::Volume(percent) => {
                ("volume", self.counted_text("system.percent", *percent as usize))
            }
            Effect::Mute => ("mute", SharedString::default()),
            Effect::OpenProgram(name) => ("open_program", name.clone().into()),
            Effect::Ask(text) => ("ask", text.clone().into()),
            Effect::Wait(minutes) => {
                ("wait", self.counted_text("mods.minutes", *minutes as usize))
            }
        };
        let text = self.counted_text(&format!("mods.effect.{name}"), count);
        let text = text.replace("{value}", &value);
        let counts_itself = matches!(
            effect,
            Effect::MoveFile(_)
                | Effect::CopyFile(_)
                | Effect::RenameFile(_)
                | Effect::RecycleFile
                | Effect::NameTaken
        );
        if count == 1 || counts_itself { text.into() } else { format!("{text} (x{count})").into() }
    }
}
