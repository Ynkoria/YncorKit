use gpui::*;
use super::{Expanded, Submitted, TextBox};

actions!(
    text_box,
    [
        Backspace, Delete, Left, Right, SelectLeft, SelectRight, Home, End, SelectHome, SelectEnd,
        SelectAll, Copy, Cut, Paste, Clear, Submit,
        NewLine, Up, Down
    ]
);

const CONTEXT: Option<&str> = Some("TextBox");

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, CONTEXT),
        KeyBinding::new("delete", Delete, CONTEXT),
        KeyBinding::new("left", Left, CONTEXT),
        KeyBinding::new("right", Right, CONTEXT),
        KeyBinding::new("shift-left", SelectLeft, CONTEXT),
        KeyBinding::new("shift-right", SelectRight, CONTEXT),
        KeyBinding::new("home", Home, CONTEXT),
        KeyBinding::new("end", End, CONTEXT),
        KeyBinding::new("shift-home", SelectHome, CONTEXT),
        KeyBinding::new("shift-end", SelectEnd, CONTEXT),
        KeyBinding::new("ctrl-a", SelectAll, CONTEXT),
        KeyBinding::new("ctrl-c", Copy, CONTEXT),
        KeyBinding::new("ctrl-x", Cut, CONTEXT),
        KeyBinding::new("ctrl-v", Paste, CONTEXT),
        KeyBinding::new("escape", Clear, CONTEXT),
        KeyBinding::new("enter", Submit, CONTEXT),
        KeyBinding::new("shift-enter", NewLine, CONTEXT),
        KeyBinding::new("up", Up, CONTEXT),
        KeyBinding::new("down", Down, CONTEXT),
    ]);
}

impl TextBox {
    pub fn with_keys(&self, area: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        area.key_context("TextBox")
            .on_action(cx.listener(|this, _: &Backspace, _, cx| this.delete(false, cx)))
            .on_action(cx.listener(|this, _: &Delete, _, cx| this.delete(true, cx)))
            .on_action(cx.listener(|this, _: &Left, _, cx| this.step(false, false, cx)))
            .on_action(cx.listener(|this, _: &Right, _, cx| this.step(true, false, cx)))
            .on_action(cx.listener(|this, _: &SelectLeft, _, cx| this.step(false, true, cx)))
            .on_action(cx.listener(|this, _: &SelectRight, _, cx| this.step(true, true, cx)))
            .on_action(cx.listener(|this, _: &Home, _, cx| this.move_to(this.edit.line().start, false, cx)))
            .on_action(cx.listener(|this, _: &End, _, cx| this.move_to(this.edit.line().end, false, cx)))
            .on_action(cx.listener(|this, _: &SelectHome, _, cx| this.move_to(this.edit.line().start, true, cx)))
            .on_action(cx.listener(|this, _: &SelectEnd, _, cx| {
                this.move_to(this.edit.line().end, true, cx);
            }))
            .on_action(cx.listener(|this, _: &SelectAll, _, cx| {
                this.edit.select_all();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &Copy, _, cx| this.copy(cx)))
            .on_action(cx.listener(|this, _: &Cut, _, cx| {
                this.copy(cx);
                this.insert("", cx);
            }))
            .on_action(cx.listener(|this, _: &Paste, _, cx| {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    this.insert(&text, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Clear, _, cx| {
                if this.is_search {
                    this.clear(cx);
                } else {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|_, _: &Submit, _, cx| cx.emit(Submitted)))
            .on_action(cx.listener(|this, _: &NewLine, _, cx| {
                if this.edit.has_lines {
                    this.insert("\n", cx);
                } else {
                    cx.emit(Expanded);
                }
            }))
            .on_action(cx.listener(|this, _: &Up, _, cx| this.change_line(-1., cx)))
            .on_action(cx.listener(|this, _: &Down, _, cx| this.change_line(1., cx)))
    }

    pub fn delete(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.edit.delete(forward);
        self.changed(cx);
    }

    fn step(&mut self, forward: bool, extend: bool, cx: &mut Context<Self>) {
        self.edit.step(forward, extend);
        cx.notify();
    }

    pub fn insert(&mut self, text: &str, cx: &mut Context<Self>) {
        self.edit.replace(self.edit.selection(), text);
        self.changed(cx);
    }

    fn copy(&self, cx: &mut Context<Self>) {
        let text = self.edit.selected_text();
        if !text.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
        }
    }
}
