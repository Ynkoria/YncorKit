use crate::main_window::{Editor, MainWindow};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::{chips, labelled};
use yncorkit_video::{Level, Quality, RATES};

impl MainWindow {
    pub fn output_tab(&self, editor: &Editor, cx: &mut Context<Self>) -> Div {
        let levels = Level::ALL.map(|level| {
            self.output_choice(level.name(), level.name().into(), editor.level == level, move |editor| editor.level = level, cx)
        });
        let rates = RATES.map(|rate| {
            let id = ("output_rate", rate as usize);
            self.output_choice(id, rate.to_string().into(), editor.rate == rate, move |editor| editor.rate = rate, cx)
        });
        let qualities = Quality::ALL.map(|quality| {
            let text = self.text(&format!("video.quality_{}", quality.name()));
            self.output_choice(quality.name(), text, editor.quality == quality, move |editor| editor.quality = quality, cx)
        });
        let formats = [("editor.smallest", false), ("editor.compatible", true)].map(|(name, value)| {
            self.output_choice(name, self.text(name), editor.is_compatible == value, move |editor| editor.is_compatible = value, cx)
        });
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(labelled(self.text("video.size"), chips().children(levels)))
            .child(labelled(self.text("video.rate"), chips().children(rates)))
            .child(labelled(self.text("video.quality"), chips().children(qualities)))
            .child(labelled(self.text("editor.format"), chips().children(formats)))
    }

    pub fn export_button(&self, editor: &Editor, cx: &mut Context<Self>) -> Stateful<Div> {
        let is_free = editor.export.is_none();
        button("export", ButtonKind::Primary, Some(icon!("video")), self.text("editor.export"))
            .w_full()
            .when(!is_free, |button| button.opacity(0.4))
            .when(is_free, |button| {
                button.on_click(cx.listener(|this, _, _, cx| this.export_film(cx)))
            })
    }

    fn output_choice(
        &self,
        id: impl Into<ElementId>,
        text: SharedString,
        is_used: bool,
        choose: impl Fn(&mut Editor) + 'static,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        chip(id, text, is_used).on_click(cx.listener(move |this, _, _, cx| {
            if let Some(editor) = &mut this.editor {
                choose(editor);
                cx.notify();
            }
        }))
    }
}
