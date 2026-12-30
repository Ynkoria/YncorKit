use crate::style::*;
use crate::text_box::TextBox;
use gpui::prelude::*;
use gpui::*;
use std::time::Duration;
use super::super::WheelWindow;
use super::super::control::{Choice, choose, open_calculator};
use super::{Panel, Tool, rows};
use yncorkit_calculator::{Rules, calculate, format_result};
use yncorkit_platform::journal;

const GOODBYE: Duration = Duration::from_millis(550);
const MAX_LINES: usize = 5;
const EXAMPLES: [&str; 4] = ["125 x 8", "480 + 20%", "sqrt(144)", "2^10"];

impl WheelWindow {
    pub fn writing_card(&self, panel: &Panel, input: &Entity<TextBox>, cx: &Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let name = panel.tool.name();
        let hint = main.text(&format!("wheel.{name}_hint"));
        let heading = rows::heading(main.text(&format!("wheel.tool.{name}")), Some(hint));
        let more = (panel.tool == Tool::Calculator).then(|| {
            let enlarge = main.text("wheel.enlarge");
            button("enlarge", ButtonKind::Plain, Some(icon!("maximize")), enlarge)
                .on_click(cx.listener(|this, _, _, cx| this.enlarge(cx)))
        });
        let answer = (panel.tool == Tool::Calculator).then(|| {
            let text = result(panel, input, cx).unwrap_or_else(|| "=".to_owned());
            title(24., text.into()).px(px(18.)).pb(px(12.)).truncate()
        });
        let message = panel.message.clone().map(|text| {
            div().text_color(rgb(highlight_color())).text_size(font_size(12.5)).px(px(18.)).pb(px(12.)).child(text)
        });
        let is_empty = panel.lines.is_empty() && input.read(cx).text().is_empty();
        let examples = (panel.tool == Tool::Calculator && is_empty).then(|| {
            let examples = EXAMPLES.map(|sum| self.sum_button(sum, sum.into(), sum.into(), cx));
            div().flex().flex_wrap().gap(px(8.)).px(px(12.)).pb(px(14.)).children(examples)
        });
        let lines = panel.lines.iter().enumerate().map(|(index, (sum, answer))| {
            let text = SharedString::from(format!("{sum} = {answer}"));
            self.sum_button(("sum", index), text, sum.clone(), cx).mx(px(12.)).mb(px(7.))
        });
        let lines: Vec<_> = lines.collect();
        rows::card()
            .child(heading.children(more))
            .child(div().px(px(12.)).pb(px(12.)).child(input.clone()))
            .children(answer)
            .children(message)
            .children(examples)
            .children(lines)
    }

    fn sum_button(
        &self,
        id: impl Into<ElementId>,
        text: SharedString,
        sum: SharedString,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(text.clone())
            .tab_index(0)
            .flex_shrink_0()
            .px(px(12.))
            .py(px(7.))
            .rounded(corner_size(8.))
            .border_1()
            .border_color(shade(0x1c))
            .bg(shade(0x0d))
            .text_size(font_size(13.))
            .truncate()
            .cursor_pointer()
            .hover(|style| style.bg(shade(0x24)))
            .focus_visible(|style| style.border_color(rgb(highlight_color())))
            .child(text)
            .on_click(cx.listener(move |this, _, window, cx| {
                if let Some(input) = this.panel.as_ref().and_then(|panel| panel.input.clone()) {
                    input.update(cx, |input, cx| input.set_text(&sum, cx));
                    input.read(cx).focus.clone().focus(window, cx);
                    cx.notify();
                }
            }))
    }

    pub fn enlarge(&self, cx: &mut Context<Self>) {
        let panel = self.panel.as_ref().filter(|panel| panel.tool == Tool::Calculator);
        if let Some(input) = panel.and_then(|panel| panel.input.as_ref()) {
            open_calculator(input.read(cx).text().to_owned(), None, cx);
        }
    }

    pub fn submit(&mut self, cx: &mut Context<Self>) {
        let Some((panel, input)) =
            self.panel.as_ref().and_then(|panel| Some((panel, panel.input.clone()?)))
        else {
            return;
        };
        if panel.tool == Tool::Calculator {
            self.finish_sum(&input, cx);
        } else {
            self.save_note(&input, cx);
        }
        cx.notify();
    }

    pub fn keep_note(&self, cx: &mut Context<Self>) {
        let Some(panel) = self.panel.as_ref().filter(|panel| panel.tool == Tool::QuickNote) else {
            return;
        };
        let Some(input) = &panel.input else {
            return;
        };
        let text = input.read(cx).text().trim().to_owned();
        if text.is_empty() || !panel.main.read(cx).settings.tools.note_kept {
            return;
        }
        let result = yncorkit_notebook::add_note(&text);
        panel.main.update(cx, |main, cx| match result {
            Ok(_) => main.refresh_notes(cx),
            Err(error) => {
                journal::note(format_args!("Could not save the note: {error}"));
                main.show_problem("wheel.note_failed", cx);
            }
        });
    }

    fn finish_sum(&mut self, input: &Entity<TextBox>, cx: &mut Context<Self>) {
        let Some(panel) = &mut self.panel else {
            return;
        };
        let Some(answer) = result(panel, input, cx) else {
            return;
        };
        let sum = input.read(cx).text().trim().to_owned();
        if panel.main.read(cx).settings.tools.calculator_copies {
            cx.write_to_clipboard(ClipboardItem::new_string(answer.clone()));
            panel.message = Some(panel.main.read(cx).text("wheel.copied"));
        }
        panel.lines.insert(0, (sum.into(), answer.clone().into()));
        panel.lines.truncate(MAX_LINES);
        input.update(cx, |input, cx| input.set_text(&answer, cx));
    }

    fn save_note(&mut self, input: &Entity<TextBox>, cx: &mut Context<Self>) {
        let text = input.read(cx).text().trim().to_owned();
        let Some(panel) = self.panel.as_mut().filter(|panel| !text.is_empty() && panel.closing.is_none())
        else {
            return;
        };
        if let Err(error) = yncorkit_notebook::add_note(&text) {
            journal::note(format_args!("Could not save the note: {error}"));
            panel.message = Some(panel.main.read(cx).text("wheel.note_failed"));
            return;
        }
        panel.message = Some(panel.main.read(cx).text("wheel.note_saved"));
        input.update(cx, |input, cx| input.set_text("", cx));
        panel.main.update(cx, |main, cx| main.refresh_notes(cx));
        if panel.main.read(cx).settings.tools.note_stays {
            return;
        }
        panel.closing = Some(cx.spawn(async move |_, cx| {
            cx.background_executor().timer(GOODBYE).await;
            cx.update(|cx| choose(Choice::Nothing, cx));
        }));
    }
}

fn result(panel: &Panel, input: &Entity<TextBox>, cx: &App) -> Option<String> {
    let decimal = panel.main.read(cx).text("number.decimal");
    let rules = Rules { angle: panel.main.read(cx).settings.tools.angle(), decimal: decimal.chars().next().unwrap_or('.') };
    calculate(input.read(cx).text(), rules).map(|value| format_result(value, &decimal))
}
