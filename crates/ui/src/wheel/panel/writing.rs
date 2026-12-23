use crate::style::*;
use crate::text_box::TextBox;
use gpui::*;
use std::time::Duration;
use super::super::WheelWindow;
use super::super::control::{Choice, choose, open_calculator};
use super::{Panel, Tool, rows};
use yncorkit_calculator::{Rules, calculate, format_result};

const GOODBYE: Duration = Duration::from_millis(550);
const MAX_LINES: usize = 5;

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
        rows::card()
            .child(heading.children(more))
            .child(div().px(px(12.)).pb(px(12.)).child(input.clone()))
            .children(answer)
            .children(message)
            .children(panel.lines.iter().map(|line| rows::note(line.clone()).truncate().flex_shrink_0()))
    }

    pub fn enlarge(&self, cx: &mut Context<Self>) {
        let panel = self.panel.as_ref().filter(|panel| panel.tool == Tool::Calculator);
        if let Some(input) = panel.and_then(|panel| panel.input.as_ref()) {
            open_calculator(input.read(cx).text().to_owned(), cx);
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
        panel.lines.insert(0, format!("{sum} = {answer}").into());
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
            eprintln!("Could not save the note: {error}");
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
