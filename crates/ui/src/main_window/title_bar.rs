use crate::style::*;
use crate::wheel;
use gpui::*;
use super::MainWindow;
use super::scene::TITLE_HEIGHT;

const CLOSE_RED: u32 = 0xc42b1c;

impl MainWindow {
    pub fn title_bar(&self, window: &Window) -> impl IntoElement {
        let resize_icon = if window.is_maximized() {
            icon!("restore")
        } else {
            icon!("maximize")
        };
        let light = shade(0x1c);
        div()
            .flex()
            .flex_shrink_0()
            .h(px(TITLE_HEIGHT))
            .pr(px(2.))
            .child(
                div()
                    .id("title_bar")
                    .flex_1()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(self.minimize_button(light))
            .child(self.window_button("maximize", resize_icon, WindowControlArea::Max, light))
            .child(self.window_button(
                "close",
                icon!("close"),
                WindowControlArea::Close,
                rgb(CLOSE_RED),
            ))
    }

    fn minimize_button(&self, hovered: Rgba) -> Stateful<Div> {
        self.title_button("minimize", icon!("minimize"), hovered).on_click(|_, window, cx| {
            if !wheel::hide_main(cx) {
                window.minimize_window();
            }
        })
    }

    fn window_button(
        &self,
        name: &'static str,
        icon: Svg,
        area: WindowControlArea,
        hovered: Rgba,
    ) -> Stateful<Div> {
        self.title_button(name, icon, hovered).window_control_area(area)
    }

    fn title_button(&self, name: &'static str, icon: Svg, hovered: Rgba) -> Stateful<Div> {
        div()
            .id(name)
            .role(Role::Button)
            .aria_label(self.text(&format!("window.{name}")))
            .flex()
            .items_center()
            .justify_center()
            .w(px(39.))
            .h_full()
            .hover(move |style| style.bg(hovered))
            .active(move |style| style.bg(hovered).opacity(0.7))
            .child(icon.size(px(11.)).text_color(rgb(text_color())))
    }
}
