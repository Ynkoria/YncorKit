use crate::main_window::MainWindow;
use crate::style::*;
use crate::wheel::{ALL_TOOLS, Tool};
use gpui::prelude::*;
use gpui::*;

impl MainWindow {
    pub fn wheel_tools(&self, cx: &mut Context<Self>) -> Div {
        let heading = self.counted_text("wheel.choose_tool", self.wheel.slice + 1);
        let tools: Vec<_> = ALL_TOOLS
            .into_iter()
            .map(|tool| self.wheel_tool(tool, cx))
            .collect();
        panel()
            .flex()
            .flex_col()
            .pt(px(13.))
            .pb(px(9.))
            .child(title(14.5, heading).px(px(16.)))
            .child(
                div()
                    .id("wheel_tools")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .mt(px(6.))
                    .pt(px(3.))
                    .px(px(16.))
                    .gap(px(8.6))
                    .overflow_y_scroll()
                    .children(tools),
            )
    }

    fn wheel_tool(&self, tool: Tool, cx: &mut Context<Self>) -> Stateful<Div> {
        let text = self.text(&format!("wheel.tool.{}", tool.name()));
        let slice = self.wheel.slice;
        let selected = self.wheel.draft.slices.get(slice) == Some(&tool);
        let color = highlight_color();
        div()
            .id(tool.name())
            .role(Role::Button)
            .aria_label(text.clone())
            .tab_index(0)
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(7.))
            .h(px(35.))
            .px(px(10.))
            .rounded(corner_size(7.))
            .border_1()
            .border_color(rgb(tone(0x4a4b50)))
            .bg(rgb(tone(0x333439)))
            .text_size(font_size(14.))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(tone(0x3f4046))))
            .focus_visible(|style| style.border_color(rgb(text_color())))
            .when(selected, |row| {
                row.border_color(rgb(color)).bg(chosen_color(color)).shadow(glow(color, 0x38, 9.))
            })
            .child(tool.icon().size(px(20.)).text_color(rgb(tinted(0xdfaea3))))
            .child(div().flex_1().min_w_0().truncate().child(text))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.change_wheel(|draft| draft.put(tool, slice), cx);
            }))
    }
}
