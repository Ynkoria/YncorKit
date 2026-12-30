use crate::main_window::MainWindow;
use crate::style::*;
use crate::wheel::{APP_TOOLS, SLICE_COUNTS, Tool, WHEEL_TOOLS};
use gpui::prelude::*;
use gpui::*;

impl MainWindow {
    pub fn app_tools(&self, cx: &mut Context<Self>) -> Div {
        let is_shown = |tool: &Tool| {
            *tool != Tool::Mods || self.settings.developer || self.wheel.draft.slices.contains(tool)
        };
        let shown = APP_TOOLS.into_iter().filter(is_shown);
        let rows = shown.map(|tool| self.wheel_tool(tool, cx)).collect();
        let more = self.more_slices(cx).map(|row| row.mx(px(16.)).mt(px(8.9)).mb(px(12.)));
        self.tool_panel("app_tools", rows).children(more)
    }

    pub fn wheel_tools(&self, cx: &mut Context<Self>) -> Div {
        let rows = WHEEL_TOOLS.into_iter().map(|tool| self.wheel_tool(tool, cx)).collect();
        self.tool_panel("wheel_tools", rows)
    }

    fn tool_panel(&self, name: &'static str, rows: Vec<Stateful<Div>>) -> Div {
        panel()
            .flex()
            .flex_col()
            .pt(px(13.))
            .overflow_hidden()
            .child(
                title(13.5, self.text(&format!("wheel.{name}")))
                    .h(px(22.))
                    .px(px(16.))
                    .truncate(),
            )
            .child(
                div()
                    .id(name)
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .mt(px(4.))
                    .pt(px(4.))
                    .pb(px(12.))
                    .px(px(16.))
                    .gap(px(8.9))
                    .overflow_y_scroll()
                    .children(rows),
            )
    }

    fn more_slices(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let used = self.wheel.draft.slices.len();
        let count = SLICE_COUNTS.into_iter().find(|count| *count > used)?;
        let text = self.text("wheel.add_slice");
        Some(
            tool_row("add_slice", text.clone())
                .border_dashed()
                .child(icon!("plus").size(px(18.)).text_color(rgb(tinted(0xdfaea3))))
                .child(div().flex_1().min_w_0().truncate().child(text))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.change_wheel(|draft| draft.set_slice_count(count), cx);
                    this.wheel.slice = used;
                })),
        )
    }

    fn wheel_tool(&self, tool: Tool, cx: &mut Context<Self>) -> Stateful<Div> {
        let text = self.text(&format!("wheel.tool.{}", tool.name()));
        let slice = self.wheel.slice;
        let selected = self.wheel.draft.slices.get(slice) == Some(&tool);
        let color = highlight_color();
        tool_row(tool.name(), text.clone())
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

fn tool_row(id: &'static str, text: SharedString) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(text)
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
}
