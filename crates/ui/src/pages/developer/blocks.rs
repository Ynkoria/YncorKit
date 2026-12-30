use crate::main_window::{Dragged, MainWindow, Selection};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::group_color;
use yncorkit_mods::{Branch, Condition, Path, Piece, Start, Step};

const WIDTH: f32 = 390.;
const INDENT: f32 = 14.;
const PILL: u32 = 0xf5efe6;
const PILL_TEXT: u32 = 0x2b2624;
const EMPTY_PILL: u32 = 0xffd9a8;

impl MainWindow {
    pub fn workspace(&self, cx: &mut Context<Self>) -> Div {
        let draft = &self.developer.draft;
        let start = Piece::from(draft.start);
        let end = Path { parents: Vec::new(), index: draft.steps.len() };
        let steps = self.step_blocks(&draft.steps, &Path::default(), start, cx);
        let hint = draft.steps.is_empty().then(|| {
            muted(12.5).pt(px(16.)).child(self.text("mods.first_step"))
        });
        let chain = div()
            .id("chain")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .p(px(16.))
            .overflow_y_scroll()
            .on_drop(cx.listener(move |this, dragged: &Dragged, _, cx| {
                this.drop_piece(dragged, end.clone(), cx);
            }))
            .on_click(cx.listener(|this, _, _, cx| this.select_piece(None, cx)))
            .child(self.start_block(draft.start, cx))
            .children(steps)
            .children(hint);
        panel()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .child(chain)
            .child(self.piece_editor(cx))
    }

    fn start_block(&self, start: Start, cx: &mut Context<Self>) -> Stateful<Div> {
        let piece = Piece::from(start);
        let hat = div()
            .absolute()
            .left_0()
            .top(px(-9.))
            .w(px(96.))
            .h(px(18.))
            .rounded_t(px(48.))
            .bg(rgb(group_color(piece.group())));
        let selected = self.developer.selected == Some(Selection::Start);
        let value = self.start_value(start).map(|value| pill(value, true));
        self.block("start", piece, selected, Path::default(), cx)
            .mt(px(9.))
            .child(hat)
            .child(div().relative().child(self.piece_text(piece)))
            .children(value)
            .on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.select_piece(Some(Selection::Start), cx);
            }))
    }

    fn step_blocks(
        &self,
        steps: &[Step],
        first: &Path,
        above: Piece,
        cx: &mut Context<Self>,
    ) -> Vec<Div> {
        let mut blocks = Vec::new();
        let mut above = above;
        for (index, step) in steps.iter().enumerate() {
            let path = Path { index, ..first.clone() };
            blocks.push(self.step_block(step, &path, above, cx));
            above = Piece::from(step);
        }
        blocks
    }

    fn step_block(&self, step: &Step, path: &Path, above: Piece, cx: &mut Context<Self>) -> Div {
        let piece = Piece::from(step);
        let color = group_color(piece.group());
        let block = div().relative().flex().flex_col().w_full().max_w(px(WIDTH)).mt(px(1.));
        let head = self.step_head(step, path, above, cx);
        let first = path.inside(Branch::First);
        match step {
            Step::If { then, otherwise, .. } => {
                let second = path.inside(Branch::Second);
                let middle = self
                    .block(&id("else", path), piece, false, second.clone(), cx)
                    .min_h(px(24.))
                    .child(self.text("mods.otherwise"));
                block
                    .child(head)
                    .child(self.inside(then, &first, piece, color, cx))
                    .child(middle)
                    .child(self.inside(otherwise, &second, piece, color, cx))
                    .child(self.foot(piece, path, cx))
            }
            Step::Repeat { steps, .. } => block
                .child(head)
                .child(self.inside(steps, &first, piece, color, cx))
                .child(self.foot(piece, path, cx)),
            _ => block.child(head),
        }
    }

    fn step_head(
        &self,
        step: &Step,
        path: &Path,
        above: Piece,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let piece = Piece::from(step);
        let chosen = Selection::Step(path.clone());
        let selected = self.developer.selected.as_ref() == Some(&chosen);
        let is_open = matches!(step, Step::If { .. } | Step::Repeat { .. });
        let target = if is_open { path.inside(Branch::First) } else { path.next() };
        let notch = div()
            .absolute()
            .left(px(18.))
            .top(px(-1.))
            .w(px(20.))
            .h(px(5.))
            .rounded_b(px(4.))
            .bg(rgb(group_color(above.group())));
        let is_finished = is_open || step.is_finished(self.developer.watched());
        let value = self.step_value(step).map(|value| pill(value, is_finished));
        let points = piece.operation().points();
        let points = (points > 0).then(|| {
            div()
                .flex_shrink_0()
                .px(px(7.))
                .rounded_full()
                .bg(rgba(0x00000050))
                .text_size(font_size(11.5))
                .child(points.to_string())
        });
        let ghost = self.ghost(piece);
        self.block(&id("step", path), piece, selected, target, cx)
            .child(notch)
            .child(div().flex_shrink_0().child(self.piece_text(piece)))
            .children(value)
            .child(div().flex_1())
            .children(points)
            .on_drag(Dragged::Step(path.clone()), move |_, _, _, cx| ghost(cx))
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.select_piece(Some(chosen.clone()), cx);
            }))
    }

    fn inside(
        &self,
        steps: &[Step],
        first: &Path,
        piece: Piece,
        color: u32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (is_empty, end) = (steps.is_empty(), Path { index: steps.len(), ..first.clone() });
        div()
            .id(SharedString::from(id("inside", first)))
            .flex()
            .flex_col()
            .min_h(px(if is_empty { 28. } else { 0. }))
            .border_l(px(INDENT))
            .border_color(rgb(color))
            .when(is_empty, |inside| {
                inside.drag_over::<Dragged>(move |style, _, _, _| style.bg(faded(color, 0x66)))
            })
            .on_drop(cx.listener(move |this, dragged: &Dragged, _, cx| {
                this.drop_piece(dragged, end.clone(), cx);
            }))
            .children(self.step_blocks(steps, first, piece, cx))
    }

    fn foot(&self, piece: Piece, path: &Path, cx: &mut Context<Self>) -> Stateful<Div> {
        self.block(&id("foot", path), piece, false, path.next(), cx).min_h(px(12.)).py_0()
    }

    fn block(
        &self,
        id: &str,
        piece: Piece,
        selected: bool,
        target: Path,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let color = group_color(piece.group());
        div()
            .id(SharedString::from(id.to_owned()))
            .role(Role::Button)
            .aria_label(self.piece_text(piece))
            .relative()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(9.))
            .w_full()
            .max_w(px(WIDTH))
            .min_h(px(36.))
            .px(px(12.))
            .py(px(4.))
            .rounded(corner_size(6.))
            .border_1()
            .border_color(rgb(if selected { 0xffffff } else { mix(color, 0xffffff, 0.22) }))
            .bg(rgb(color))
            .text_size(font_size(13.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(white())
            .cursor_pointer()
            .drag_over::<Dragged>(move |style, _, _, _| {
                style.bg(rgb(mix(color, 0xffffff, 0.25))).border_color(white())
            })
            .on_drop(cx.listener(move |this, dragged: &Dragged, _, cx| {
                this.drop_piece(dragged, target.clone(), cx);
            }))
    }

    fn start_value(&self, start: Start) -> Option<SharedString> {
        match start {
            Start::Wheel => None,
            Start::Shortcut { number } => Some(format!("Ctrl + Alt + {number}").into()),
            Start::Time { hour, minute } => Some(format!("{hour:02}:{minute:02}").into()),
            Start::NewFile { folder } => Some(self.folder_text(folder)),
            Start::LowBattery { percent } => {
                Some(self.counted_text("system.percent", percent as usize))
            }
        }
    }

    pub fn step_value(&self, step: &Step) -> Option<SharedString> {
        let written = |text: &str| {
            let text = if text.trim().is_empty() { self.text("mods.empty") } else { text.to_owned().into() };
            Some(text)
        };
        match step {
            Step::If { condition: Condition::FileKind { kind }, .. } => {
                Some(self.text(&format!("mods.kind.{}", kind.name())))
            }
            Step::If { condition: Condition::BatteryBelow { percent }, .. } => {
                Some(self.battery_text(*percent))
            }
            Step::Repeat { times, .. } => Some(self.counted_text("mods.times", *times as usize)),
            Step::Wait { minutes } => Some(self.counted_text("mods.minutes", *minutes as usize)),
            Step::Ask { text: value }
            | Step::Notify { text: value }
            | Step::Note { text: value }
            | Step::CopyText { text: value }
            | Step::OpenPage { address: value }
            | Step::OpenProgram { name: value }
            | Step::RenameFile { before: value } => written(value),
            Step::OpenFolder { folder }
            | Step::MoveFile { folder }
            | Step::CopyFile { folder } => Some(self.folder_text(*folder)),
            Step::Volume { percent } => {
                Some(self.counted_text("system.percent", *percent as usize))
            }
            Step::Mute | Step::RecycleFile => None,
        }
    }

    pub fn battery_text(&self, percent: u32) -> SharedString {
        let percent = self.counted_text("system.percent", percent as usize);
        self.text("mods.battery_below").replace("{percent}", &percent).into()
    }
}

fn pill(text: SharedString, is_finished: bool) -> Div {
    div()
        .relative()
        .min_w_0()
        .truncate()
        .px(px(10.))
        .py(px(1.))
        .rounded_full()
        .bg(rgb(if is_finished { PILL } else { EMPTY_PILL }))
        .text_size(font_size(12.5))
        .text_color(rgb(PILL_TEXT))
        .child(text)
}

fn id(name: &str, path: &Path) -> String {
    let parents = path.parents.iter().map(|(index, branch)| {
        format!("{index}{}", if *branch == Branch::First { "a" } else { "b" })
    });
    format!("{name}-{}-{}", parents.collect::<String>(), path.index)
}
