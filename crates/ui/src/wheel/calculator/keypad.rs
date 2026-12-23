use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::{Calculator, chosen};
use yncorkit_calculator::Angle;

const KEY_HEIGHT: f32 = 44.;
const GAP: f32 = 8.;
const CLEAR: &str = "C";
const EQUALS: &str = "=";
const DECIMAL: &str = ",";

type Row = &'static [&'static str];

const KEYS: [Row; 5] = [
    &[CLEAR, "(", ")", "÷"],
    &["7", "8", "9", "×"],
    &["4", "5", "6", "-"],
    &["1", "2", "3", "+"],
    &["0", DECIMAL, "%", EQUALS],
];

const FUNCTIONS: [Row; 4] = [
    &["sin", "cos", "tan", "√"],
    &["asin", "acos", "atan", "^"],
    &["ln", "log", "abs", "x²"],
    &["π", "e", "!", "10ⁿ"],
];

impl Calculator {
    pub fn keypad(&self, scientific: bool, cx: &mut Context<Self>) -> Div {
        let functions = if scientific { &FUNCTIONS[..] } else { &[] };
        let functions = functions.iter().map(|keys| (*keys, true));
        let rows = functions.chain(KEYS.into_iter().map(|keys| (keys, false)));
        let rows = rows.map(|(keys, small)| {
            let keys: Vec<_> = keys.iter().map(|key| self.key(key, small, cx)).collect();
            div().flex().gap(px(GAP)).children(keys)
        });
        let rows: Vec<_> = rows.collect();
        div()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .children(scientific.then(|| self.angle_picker(cx)))
            .children(rows)
    }

    fn angle_picker(&self, cx: &mut Context<Self>) -> Div {
        let angles = [(Angle::Degrees, "degrees"), (Angle::Radians, "radians")];
        let angles = angles.map(|(angle, name)| {
            let text = self.text(&format!("calculator.{name}"), cx);
            button(name, chosen(self.rules.angle == angle), None, text).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.rules.angle = angle;
                    this.focus_input(window, cx);
                    cx.notify();
                },
            ))
        });
        div().flex().gap(px(6.)).children(angles)
    }

    fn key(&self, key: &'static str, small: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let label = if key == DECIMAL { self.decimal.clone() } else { key.into() };
        button(key, chosen(key == EQUALS), None, label)
            .flex_1()
            .flex_basis(px(0.))
            .min_w_0()
            .px(px(2.))
            .h(px(if small { 34. } else { KEY_HEIGHT }))
            .text_size(font_size(if small { 15. } else { 19. }))
            .when(small, |button| button.text_color(rgb(highlight_color())))
            .on_click(cx.listener(move |this, _, window, cx| this.press(key, window, cx)))
    }

    fn press(&mut self, key: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        if key == EQUALS {
            self.finish(cx);
            return self.focus_input(window, cx);
        }
        let decimal = self.decimal.clone();
        self.input.update(cx, |input, cx| match key {
            CLEAR => input.set_text("", cx),
            DECIMAL => input.insert(&decimal, cx),
            "x²" => input.insert("^2", cx),
            "10ⁿ" => input.insert("10^", cx),
            "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "ln" | "log" | "abs" | "√" => {
                input.insert(&format!("{key}("), cx);
            }
            key => input.insert(key, cx),
        });
        self.focus_input(window, cx);
    }

    pub fn write(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| input.insert(text, cx));
        self.focus_input(window, cx);
    }

    pub fn focus_input(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.read(cx).focus.clone().focus(window, cx);
    }
}
