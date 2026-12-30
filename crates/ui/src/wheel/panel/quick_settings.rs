use crate::main_window::{MainWindow, Page};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::super::WheelWindow;
use super::{Panel, rows};
use yncorkit_colors::Color;

impl WheelWindow {
    pub fn settings_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let theme = main.settings.theme.clone();
        let streaming = main.streaming();
        let has_tray = main.settings.wheel.tray;
        let [heading, all] = ["menu.settings", "wheel.all_settings"].map(|name| main.text(name));
        let [private, private_note] =
            ["settings.streaming", "settings.streaming_description"].map(|name| main.text(name));
        let [tray, tray_note] =
            ["settings.tray", "settings.tray_description"].map(|name| main.text(name));
        let [accent, animation] = ["theme.accent", "wheel.animation"].map(|name| main.text(name));
        let motions = [
            (Motion::Fast, "theme.fast"),
            (Motion::Smooth, "theme.smooth"),
            (Motion::Off, "theme.off"),
        ];
        let motions = motions.map(|(motion, name)| (motion, name, main.text(name)));
        let color = self.light();
        let private_switch = switch("panel_streaming", streaming, private.clone()).on_click(
            cx.listener(|this, _, _, cx| this.with_main(cx, MainWindow::toggle_streaming)),
        );
        let tray_switch = switch("panel_tray", has_tray, tray.clone()).on_click(cx.listener(
            |this, _, _, cx| {
                this.with_main(cx, |main, cx| {
                    main.switch_wheel(|wheel| wheel.tray = !wheel.tray, cx);
                });
            },
        ));
        let colors = theme.accents().into_iter().enumerate().map(|(index, dot)| {
            swatch(index, dot, dot == theme.accent)
                .on_click(self.change_look(move |theme| theme.accent = dot, cx))
        });
        let colors = div().flex().gap(px(4.)).children(colors);
        let motions = segments().children(motions.map(|(motion, name, text)| {
            segment(name, None, text, theme.motion == motion, color)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.with_main(cx, |main, cx| {
                        main.change_saved_theme(&|theme| theme.motion = motion, cx);
                        main.switch_wheel(|wheel| wheel.motion = None, cx);
                    });
                }))
        }));
        let open = self.open_page("panel_settings", all, Page::Settings, cx);
        let plain = |icon: Svg, name: SharedString| {
            rows::line()
                .child(icon.flex_shrink_0().size(px(19.)).text_color(rgb(color)))
                .child(title(13.5, name).flex_1().min_w_0().truncate())
        };
        rows::card()
            .pb(px(5.))
            .child(rows::heading(heading, None).child(open))
            .child(rows::row(icon!("eye-off"), color, private, private_note).child(private_switch))
            .child(rows::row(icon!("window"), color, tray, tray_note).child(tray_switch))
            .child(plain(icon!("palette"), accent).child(colors))
            .child(plain(icon!("curve"), animation).child(motions))
    }

    fn change_look(
        &self,
        change: impl Fn(&mut Theme) + 'static,
        cx: &mut Context<Self>,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        cx.listener(move |this, _, _, cx| {
            this.with_main(cx, |main, cx| main.change_saved_theme(&change, cx));
        })
    }
}

fn swatch(index: usize, color: u32, is_used: bool) -> Stateful<Div> {
    div()
        .id(("panel_accent", index))
        .role(Role::Button)
        .aria_label(Color::from(color).hex())
        .aria_toggled(if is_used { Toggled::True } else { Toggled::False })
        .tab_index(0)
        .p(px(3.))
        .rounded_full()
        .border_1()
        .border_color(transparent_black())
        .when(is_used, |dot| dot.border_color(rgb(text_color())))
        .cursor_pointer()
        .focus_visible(|style| style.border_color(rgb(highlight_color())))
        .child(div().size(px(18.)).rounded_full().bg(rgb(color)))
}
