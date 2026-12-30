use crate::main_window::{MainWindow, ToolOrder};
use crate::module::{Category, Module};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;

impl MainWindow {
    pub fn tool_filters(&self, cx: &mut Context<Self>) -> Div {
        let toolbox = &self.toolbox;
        let known: Vec<_> = Module::available().collect();
        let all = self.counted_text("module.all", known.len());
        let all = sliding_chip("categories", "all", all, toolbox.category.is_none()).on_click(cx.listener(
            |this, _, _, cx| this.change_toolbox(|toolbox| toolbox.category = None, cx),
        ));
        let categories = Category::ALL.map(|category| {
            let count = known.iter().filter(|module| module.category() == category).count();
            let text = format!("{} ({count})", self.text(&format!("tools.{}", category.name())));
            let is_chosen = toolbox.category == Some(category);
            sliding_chip("categories", category.name(), text.into(), is_chosen).on_click(cx.listener(
                move |this, _, _, cx| {
                    let wanted = (!is_chosen).then_some(category);
                    this.change_toolbox(|toolbox| toolbox.category = wanted, cx);
                },
            ))
        });
        let states = [(true, "on"), (false, "off")].map(|(state, name)| {
            let count = known.iter().filter(|module| self.is_on(**module) == state).count();
            let text = format!("{} ({count})", self.text(&format!("module.{name}")));
            let is_chosen = toolbox.shows_on == Some(state);
            chip(name, text.into(), is_chosen).on_click(cx.listener(move |this, _, _, cx| {
                let wanted = (!is_chosen).then_some(state);
                this.change_toolbox(|toolbox| toolbox.shows_on = wanted, cx);
            }))
        });
        let line = div().w(px(1.)).h(px(18.)).mx(px(3.)).bg(line_color()).into_any_element();
        let chips = std::iter::once(all).chain(categories).map(IntoElement::into_any_element);
        let states = states.map(IntoElement::into_any_element);
        filter_bar(chips.chain([line]).chain(states), div().child(self.tool_order(cx)))
    }

    fn tool_order(&self, cx: &mut Context<Self>) -> Div {
        let toolbox = &self.toolbox;
        let text = self.text(&format!("order.{}", toolbox.order.name()));
        let opener = button("tool_order", ButtonKind::Plain, Some(icon!("sort")), text)
            .h(px(28.))
            .child(icon!("down").size(px(13.)).text_color(rgb(muted_color())))
            .when(!toolbox.is_order_open, |opener| {
                opener.on_click(cx.listener(|this, _, _, cx| {
                    this.change_toolbox(|toolbox| toolbox.is_order_open = true, cx);
                }))
            });
        let list = toolbox.is_order_open.then(|| {
            let rows = ToolOrder::ALL.map(|order| {
                let text = self.text(&format!("order.{}", order.name()));
                menu_row(order.name(), text, order == toolbox.order).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.change_toolbox(
                            |toolbox| (toolbox.order, toolbox.is_order_open) = (order, false),
                            cx,
                        );
                    },
                ))
            });
            menu_list("tool_orders").children(rows).on_mouse_down_out(cx.listener(
                |this, _, _, cx| {
                    this.change_toolbox(|toolbox| toolbox.is_order_open = false, cx);
                },
            ))
        });
        drop_list(opener, list)
    }
}
