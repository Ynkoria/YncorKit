use crate::main_window::{Kind, MainWindow, OpenList, SavedOrder};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;

pub fn kind_icon(kind: Kind) -> Svg {
    match kind {
        Kind::Note => icon!("document"),
        Kind::Screenshot => icon!("picture"),
        Kind::Video => icon!("video"),
    }
}

impl MainWindow {
    pub fn saved_filters(&self, cx: &mut Context<Self>) -> Div {
        let counts = Kind::ALL.map(|kind| self.saved_items(kind).len());
        let chosen = self.library.kind;
        let all = self.counted_text("saved.all", counts.iter().sum());
        let all = sliding_chip("saved_kinds", "all", all, chosen.is_none())
            .on_click(cx.listener(|this, _, _, cx| this.choose_kind(None, cx)));
        let kinds = Kind::ALL.into_iter().zip(counts).map(|(kind, count)| {
            let text = format!("{} ({count})", self.text(&format!("menu.{}", kind.name())));
            let is_chosen = chosen == Some(kind);
            sliding_chip("saved_kinds", kind.name(), text.into(), is_chosen).on_click(cx.listener(
                move |this, _, _, cx| this.choose_kind((!is_chosen).then_some(kind), cx),
            ))
        });
        let chips: Vec<_> =
            std::iter::once(all).chain(kinds).map(IntoElement::into_any_element).collect();
        filter_bar(chips, div().child(self.saved_order(cx)).child(self.view_choice(cx)))
    }

    fn choose_kind(&mut self, kind: Option<Kind>, cx: &mut Context<Self>) {
        self.change_library(
            |library| (library.kind, library.shows_all) = (kind, kind.is_some()),
            cx,
        );
    }

    fn saved_order(&self, cx: &mut Context<Self>) -> Div {
        let is_open = self.library.open_list == Some(OpenList::Order);
        let text = self.text(&format!("order.{}", self.library.order.name()));
        let opener = button("saved_order", ButtonKind::Plain, Some(icon!("sort")), text)
            .h(px(28.))
            .child(icon!("down").size(px(13.)).text_color(rgb(muted_color())))
            .when(!is_open, |opener| {
                opener.on_click(cx.listener(|this, _, _, cx| {
                    this.change_library(|library| library.open_list = Some(OpenList::Order), cx);
                }))
            });
        let list = is_open.then(|| {
            let rows = SavedOrder::ALL.map(|order| {
                let text = self.text(&format!("order.{}", order.name()));
                menu_row(order.name(), text, order == self.library.order).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.change_library(
                            |library| (library.order, library.open_list) = (order, None),
                            cx,
                        );
                    },
                ))
            });
            self.closing_list("saved_orders", cx).children(rows)
        });
        drop_list(opener, list)
    }

    fn view_choice(&self, cx: &mut Context<Self>) -> Div {
        let views = [(false, "grid", icon!("grid")), (true, "list", icon!("list"))];
        segments().flex_shrink_0().children(views.map(|(as_list, name, icon)| {
            let is_chosen = self.settings.saved_as_list == as_list;
            segment(name, Some(icon), self.text(&format!("saved.{name}")), is_chosen, highlight_color())
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_saved_view(as_list, cx)))
        }))
    }
}
