use crate::language::searchable;
use crate::main_window::{Dragged, MainWindow, Selection};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_mods::{Condition, FileKind, Folder, Path, Piece, Start, Step};

const MAX_PROGRAMS: usize = 5;
const PERCENT_STEP: u32 = 5;

type Choice = (SharedString, bool, Change);

#[derive(Clone)]
enum Change {
    Start(Start),
    Step(Step),
}

impl MainWindow {
    pub fn piece_editor(&self, cx: &mut Context<Self>) -> Div {
        let area = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(9.))
            .min_h(px(92.))
            .px(px(16.))
            .py(px(11.))
            .border_t_1()
            .border_color(line_color());
        if self.developer.selected == Some(Selection::Start) {
            let start = self.developer.draft.start;
            return area
                .child(title(13.5, self.piece_text(Piece::from(start))))
                .child(self.start_editor(start, cx));
        }
        let Some((path, step)) = self.developer.selected_step() else {
            return area.child(muted(12.5).child(self.text("mods.choose_piece")));
        };
        area.child(self.step_tools(path, Piece::from(step), cx)).child(self.step_editor(step, cx))
    }

    fn step_tools(&self, path: &Path, piece: Piece, cx: &mut Context<Self>) -> Div {
        let remove = path.clone();
        let remove = button("remove_step", ButtonKind::Plain, None, self.text("mods.remove"))
            .on_click(cx.listener(move |this, _, _, cx| this.remove_piece(&remove, cx)));
        let tools = div().flex().items_center().gap(px(8.));
        let tools = tools.child(div().flex_1().child(title(13.5, self.piece_text(piece))));
        let above = path.index.checked_sub(1).map(|index| Path { index, ..path.clone() });
        let below = Path { index: path.index + 1, ..path.clone() };
        let below = self.developer.draft.step(&below).map(|_| below.next());
        let moves = [("mods.up", icon!("up"), above), ("mods.down", icon!("down"), below)];
        let moves: Vec<_> = moves
            .into_iter()
            .filter_map(|(name, icon, target)| Some((name, icon, target?)))
            .map(|(name, icon, target)| {
                let from = Dragged::Step(path.clone());
                button(name, ButtonKind::Plain, Some(icon), self.text(name)).on_click(cx.listener(
                    move |this, _, _, cx| this.drop_piece(&from, target.clone(), cx),
                ))
            })
            .collect();
        tools.children(moves).child(remove)
    }

    fn start_editor(&self, start: Start, cx: &mut Context<Self>) -> Div {
        let change = Change::Start;
        match start {
            Start::Wheel => muted(12.5).child(self.text("mods.wheel_hint")),
            Start::Shortcut { number } => {
                let numbers = (1..=9).map(|other| {
                    (other.to_string().into(), other == number, change(Start::Shortcut { number: other }))
                });
                self.choices(numbers.collect(), cx)
            }
            Start::Time { hour, minute } => {
                let at = |hour, minute| change(Start::Time { hour, minute });
                let hours = [at((hour + 23) % 24, minute), at((hour + 1) % 24, minute)];
                let minutes = [at(hour, (minute + 55) % 60), at(hour, (minute + 5) % 60)];
                div()
                    .flex()
                    .gap(px(14.))
                    .child(self.stepper("hour", format!("{hour:02}").into(), hours.map(Some), cx))
                    .child(self.stepper("minute", format!("{minute:02}").into(), minutes.map(Some), cx))
            }
            Start::NewFile { folder } => {
                self.folders(folder, None, |folder| change(Start::NewFile { folder }), cx)
            }
            Start::LowBattery { percent } => self.percents(
                percent,
                PERCENT_STEP,
                |percent| change(Start::LowBattery { percent }),
                cx,
            ),
        }
    }

    fn step_editor(&self, step: &Step, cx: &mut Context<Self>) -> Div {
        let watched = self.developer.watched();
        let change = Change::Step;
        match step {
            Step::If { condition, then, otherwise } => {
                let with = |condition| {
                    let (then, otherwise) = (then.clone(), otherwise.clone());
                    change(Step::If { condition, then, otherwise })
                };
                self.condition_editor(*condition, with, cx)
            }
            Step::Repeat { times, steps } => {
                let with = |times| change(Step::Repeat { times, steps: steps.clone() });
                let around = [(*times > 1).then(|| with(times - 1)), (*times < 20).then(|| with(times + 1))];
                self.stepper("times", self.counted_text("mods.times", *times as usize), around, cx)
            }
            Step::Wait { minutes } => {
                let choices = [1, 5, 10, 15, 30, 45, 60, 120].map(|other| {
                    let text = self.counted_text("mods.minutes", other as usize);
                    (text, other == *minutes, change(Step::Wait { minutes: other }))
                });
                self.choices(choices.to_vec(), cx)
            }
            Step::Volume { percent } => {
                self.percents(*percent, 0, |percent| change(Step::Volume { percent }), cx)
            }
            Step::OpenFolder { folder } => {
                self.folders(*folder, None, |folder| change(Step::OpenFolder { folder }), cx)
            }
            Step::MoveFile { folder } => {
                self.folders(*folder, watched, |folder| change(Step::MoveFile { folder }), cx)
            }
            Step::CopyFile { folder } => {
                self.folders(*folder, watched, |folder| change(Step::CopyFile { folder }), cx)
            }
            Step::OpenProgram { name } => self.program_editor(name, cx),
            Step::Mute => muted(12.5).child(self.text("mods.no_setting")),
            Step::RecycleFile => muted(12.5).child(self.text("mods.recycle_hint")),
            Step::RenameFile { .. } => self.writing(Some("mods.rename_hint")),
            Step::OpenPage { .. } => self.writing(Some("mods.page_hint")),
            _ => self.writing(None),
        }
    }

    fn writing(&self, hint: Option<&str>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(self.developer.value.clone())
            .children(hint.map(|hint| muted(12.).child(self.text(hint))))
    }

    fn condition_editor(
        &self,
        condition: Condition,
        with: impl Fn(Condition) -> Change,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut choices = Vec::new();
        if self.developer.watched().is_some() {
            choices.extend(FileKind::ALL.map(|kind| {
                let other = Condition::FileKind { kind };
                (self.text(&format!("mods.kind.{}", kind.name())), other == condition, with(other))
            }));
        }
        choices.extend([10, 20, 30, 50].map(|percent| {
            let other = Condition::BatteryBelow { percent };
            (self.battery_text(percent), other == condition, with(other))
        }));
        self.choices(choices, cx)
    }

    fn program_editor(&self, chosen: &str, cx: &mut Context<Self>) -> Div {
        let wanted = searchable(self.developer.value.read(cx).text().trim());
        let programs = self.developer.programs.iter().flatten();
        let found = programs.filter(|name| searchable(name).contains(&wanted)).take(MAX_PROGRAMS);
        let choices = found.map(|name| {
            let step = Step::OpenProgram { name: name.clone() };
            (name.clone().into(), name == chosen, Change::Step(step))
        });
        let choices: Vec<_> = choices.collect();
        self.writing(Some("mods.program_hint")).child(self.choices(choices, cx))
    }

    fn folders(
        &self,
        chosen: Folder,
        without: Option<Folder>,
        with: impl Fn(Folder) -> Change,
        cx: &mut Context<Self>,
    ) -> Div {
        let folders = Folder::ALL.into_iter().filter(|folder| Some(*folder) != without);
        let choices =
            folders.map(|folder| (self.folder_text(folder), folder == chosen, with(folder)));
        self.choices(choices.collect(), cx)
    }

    fn percents(
        &self,
        percent: u32,
        least: u32,
        with: impl Fn(u32) -> Change,
        cx: &mut Context<Self>,
    ) -> Div {
        let lower = (percent > least).then(|| with(percent.saturating_sub(PERCENT_STEP).max(least)));
        let higher = (percent < 100).then(|| with((percent + PERCENT_STEP).min(100)));
        let text = self.counted_text("system.percent", percent as usize);
        self.stepper("percent", text, [lower, higher], cx)
    }

    fn stepper(
        &self,
        name: &str,
        value: SharedString,
        around: [Option<Change>; 2],
        cx: &mut Context<Self>,
    ) -> Div {
        let mut buttons = Vec::new();
        for (sign, change) in ["−", "+"].into_iter().zip(around) {
            let id = SharedString::from(format!("{name}{sign}"));
            let step = button(id, ButtonKind::Plain, None, sign.into()).w(px(36.));
            buttons.push(match change {
                Some(change) => step.on_click(
                    cx.listener(move |this, _, _, cx| this.apply_change(change.clone(), cx)),
                ),
                None => step.opacity(0.4).tab_stop(false),
            });
        }
        let mut buttons = buttons.into_iter();
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .children(buttons.next())
            .child(title(14., value).min_w(px(56.)).text_center())
            .children(buttons)
    }

    fn choices(&self, choices: Vec<Choice>, cx: &mut Context<Self>) -> Div {
        let choices: Vec<_> = choices
            .into_iter()
            .enumerate()
            .map(|(index, (text, chosen, change))| {
                segment(("choice", index), None, text, chosen, highlight_color())
                    .flex_none()
                    .h(px(28.))
                    .m_0()
                    .when(!chosen, |choice| choice.border_color(rgb(tone(0x48494f))))
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.apply_change(change.clone(), cx)),
                    )
            })
            .collect();
        div().flex().flex_wrap().gap(px(6.)).children(choices)
    }

    fn apply_change(&mut self, change: Change, cx: &mut Context<Self>) {
        match change {
            Change::Start(start) => self.change_start(start, cx),
            Change::Step(step) => self.change_step(step, cx),
        }
    }

    pub fn folder_text(&self, folder: Folder) -> SharedString {
        self.text(&format!("mods.folder.{}", folder.name()))
    }
}
