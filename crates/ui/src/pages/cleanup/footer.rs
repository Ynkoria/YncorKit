use crate::language::{format_count, format_size};
use crate::main_window::{Cleanup, MainWindow, Page};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_plugins::cleanup::Amount;

impl MainWindow {
    pub fn cleanup_footer(&self, cx: &mut Context<Self>) -> Option<Div> {
        let cleanup = self.cleanup.as_ref().filter(|_| self.page == Page::Cleanup)?;
        let bar = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(10.))
            .px(px(22.))
            .py(px(12.))
            .border_t_1()
            .border_color(line_color());
        let status = |text| div().flex_1().min_w_0().child(title(14.5, text));
        let Some(count) = cleanup.cleaning else {
            let total = Amount {
                files: cleanup.total.files(),
                bytes: cleanup.total.bytes(),
            };
            let text = self
                .text("cleanup.selected")
                .replace("{amount}", &self.amount_text(total));
            return Some(
                bar.child(status(text.into()))
                    .child(self.leave_button(cx))
                    .child(self.continue_button(cleanup, cx)),
            );
        };
        let text = self
            .text("cleanup.cleaning")
            .replace("{done}", &format_count(&self.translation, cleanup.done().min(count)))
            .replace("{count}", &format_count(&self.translation, count));
        let stop = button("stop_cleaning", ButtonKind::Plain, None, self.text("cleanup.stop"))
            .on_click(cx.listener(|this, _, _, _| this.stop_cleaning()));
        Some(bar.child(status(text.into())).child(stop))
    }

    fn leave_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        button("leave_cleanup", ButtonKind::Plain, None, self.text("button.cancel"))
            .on_click(cx.listener(|this, _, _, cx| this.go_to(Page::Tools, cx)))
    }

    fn continue_button(&self, cleanup: &Cleanup, cx: &mut Context<Self>) -> Stateful<Div> {
        let ready = cleanup.total.files() > 0 && !cleanup.is_scanning();
        button("clean", ButtonKind::Accent, None, self.text("button.continue"))
            .when(!ready, |button| button.opacity(0.4).tab_stop(false))
            .when(ready, |button| {
                button.on_click(cx.listener(|this, _, window, cx| this.ask_to_clean(window, cx)))
            })
    }

    pub fn amount_text(&self, amount: Amount) -> SharedString {
        self.fill_amount("cleanup.amount", amount)
    }

    pub fn fill_amount(&self, name: &str, amount: Amount) -> SharedString {
        self.text(name)
            .replace("{files}", &format_count(&self.translation, amount.files))
            .replace("{size}", &format_size(&self.translation, amount.bytes))
            .into()
    }
}
