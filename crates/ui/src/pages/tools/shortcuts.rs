use crate::main_window::{MainWindow, Page};
use crate::module::{Category, Module};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;

type Shortcut = (&'static str, &'static [Module], fn() -> Svg);

const SHORTCUTS: [Shortcut; 3] = [
    ("speed", &[Module::Speed], || icon!("speed")),
    ("internet", &[Module::DnsCache, Module::Proxy], || icon!("globe")),
    ("cleaning", &[Module::Cleanup], || icon!("clean")),
];

impl MainWindow {
    pub fn shortcuts(&self, cx: &mut Context<Self>) -> Option<Div> {
        let mut cards = Vec::new();
        for (name, modules, icon) in SHORTCUTS {
            let offered = |module: Module| Module::available().any(|known| known == module) && self.is_on(module);
            let offered: Vec<_> = modules.iter().copied().filter(|module| offered(*module)).collect();
            let heading = self.text(&format!("shortcut.{name}.title"));
            let description = match offered[..] {
                [] => continue,
                [one] if modules.len() > 1 => self.text(&format!("tool.{}.title", one.name())),
                _ => self.text(&format!("shortcut.{name}.description")),
            };
            let page = offered[0].page();
            if self.matches_search(&[heading.clone(), description.clone()], cx) {
                cards.push(self.shortcut(name, page, [heading, description], icon(), cx));
            }
        }
        (!cards.is_empty())
            .then(|| div().flex().flex_shrink_0().gap(px(14.)).children(cards))
    }

    fn shortcut(
        &self,
        name: &'static str,
        page: Option<Page>,
        [heading, description]: [SharedString; 2],
        icon: Svg,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        panel()
            .id(name)
            .role(Role::Button)
            .aria_label(heading.clone())
            .tab_index(0)
            .flex()
            .flex_1()
            .flex_basis(px(0.))
            .min_w_0()
            .items_center()
            .gap(px(12.))
            .px(px(14.))
            .py(px(9.))
            .cursor_pointer()
            .hover(|style| style.border_color(faded(accent_color(), 0x99)))
            .focus_visible(|style| style.border_color(rgb(accent_color())))
            .child(icon.size(px(20.)).text_color(rgb(highlight_color())))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(title(14.5, heading).truncate())
                    .child(muted(12.5).truncate().child(description)),
            )
            .on_click(cx.listener(move |this, _, _, cx| match page {
                Some(page) => this.go_to(page, cx),
                None => this.open_tools_of(Category::Internet, cx),
            }))
    }
}
