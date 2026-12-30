use crate::main_window::MainWindow;
use crate::style::*;
use crate::wheel::VideoOptions;
use gpui::*;

const FIELD: f32 = 200.;
const LABEL: f32 = 112.;

impl MainWindow {
    pub fn video_row(&self, name: &str, content: Div) -> Div {
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(muted(13.).w(px(LABEL)).flex_shrink_0().child(self.text(name)))
            .child(content.flex_1().min_w_0())
    }

    pub fn video_section(&self, icon: Svg, name: &str) -> Div {
        let heading = div()
            .flex()
            .items_center()
            .gap(px(7.))
            .child(icon.size(px(15.)).text_color(rgb(highlight_color())))
            .child(title(13., self.text(name)).text_color(rgb(highlight_color())));
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .pt(px(14.))
            .border_t_1()
            .border_color(line_color())
            .child(heading)
    }

    pub fn video_field(&self, name: &str, content: Div) -> Div {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(FIELD))
            .gap(px(6.))
            .child(muted(12.5).child(self.text(name)))
            .child(content)
    }

    pub fn video_switch(
        &self,
        name: &'static str,
        is_on: bool,
        value: fn(&mut VideoOptions) -> &mut bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let text = self.text(name);
        let switch = switch(name, is_on, text.clone()).on_click(cx.listener(move |this, _, _, cx| {
            this.change_tools(|tools| *value(&mut tools.video) ^= true, cx);
        }));
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.))
            .min_h(px(24.))
            .text_size(font_size(13.))
            .child(div().min_w_0().child(text))
            .child(switch)
    }

    pub fn video_chip(
        &self,
        id: impl Into<ElementId>,
        text: SharedString,
        used: bool,
        choose: impl Fn(&mut VideoOptions) + 'static,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        chip(id, text, used).on_click(cx.listener(move |this, _, _, cx| {
            this.change_tools(|tools| choose(&mut tools.video), cx);
        }))
    }
}

pub fn fields() -> Div {
    div().flex().flex_wrap().gap_x(px(20.)).gap_y(px(12.))
}

pub fn chips() -> Div {
    div().flex().flex_wrap().gap(px(6.))
}
