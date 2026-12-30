use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use std::sync::Arc;
use std::time::Duration;
use super::super::media_pin::{MediaPin, show_pin};
use super::super::playing::Playing;
use super::super::{Tool, WheelWindow};
use super::{Panel, rows};
use crate::main_window::MainWindow;
use crate::safety::backup::Kind;
use yncorkit_platform::media::{Player, Press};

const PICTURE: f32 = 104.;

fn clock(time: Duration) -> SharedString {
    let seconds = time.as_secs();
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}").into()
    } else {
        format!("{minutes}:{seconds:02}").into()
    }
}

impl WheelWindow {
    pub fn media_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let Some(playing) = panel.playing.clone() else {
            return rows::card();
        };
        let media = playing.read(cx);
        let main = panel.main.read(cx);
        let is_hidden = main.streaming();
        let shows_all = !main.settings.tools.media_playing;
        let first = media.first().map(|player| player.id.clone());
        let mut shown: Vec<_> = media
            .players
            .iter()
            .flatten()
            .filter(|player| shows_all || player.is_playing)
            .enumerate()
            .map(|(index, player)| {
                let name = if is_hidden || player.title.trim().is_empty() {
                    main.counted_text("media.player", index + 1)
                } else {
                    player.title.clone().into()
                };
                let artist = if is_hidden { SharedString::default() } else { player.artist.clone().into() };
                (player.clone(), name, artist)
            })
            .collect();
        shown.sort_by_key(|(player, ..)| first.as_ref() != Some(&player.id));
        let note = if media.has_failed {
            Some(main.text("media.failed"))
        } else {
            (media.players.is_some() && shown.is_empty()).then(|| main.text("media.none"))
        };
                let picture = media.picture().filter(|_| !is_hidden);
        let list: Vec<_> = shown
            .into_iter()
            .enumerate()
            .map(|(index, (player, name, artist))| {
                let buttons = media_buttons(index, &player, &panel.main, &playing, cx);
                if index > 0 {
                    return rows::row(icon!("media"), self.light(), name, artist).child(buttons);
                }
                self.large_player(&player, name, artist, picture.clone(), buttons)
            })
            .collect();
        rows::card()
            .max_h_full()
            .min_h_0()
            .child(self.media_heading(panel, cx))
            .children(panel.chooses_pin.then(|| self.pin_choices(panel, cx)))
            .child(
                div()
                    .id("players")
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .pb(px(5.))
                    .overflow_y_scroll()
                    .children(list),
            )
            .children(note.map(rows::note))
    }

    fn media_heading(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let is_pinned = main.settings.tools.media_pin != MediaPin::Off;
        let kind = if is_pinned { ButtonKind::Accent } else { ButtonKind::Plain };
        let name = main.text(if is_pinned { "media.pinned" } else { "media.pin" });
        let pin = button("pin_media", kind, Some(icon!("pin")), name);
        rows::heading(main.text("wheel.tool.media"), None).child(pin.on_click(cx.listener(
            |this, _, _, cx| {
                if let Some(panel) = &mut this.panel {
                    panel.chooses_pin ^= true;
                    cx.notify();
                }
            },
        )))
    }

    fn pin_choices(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let used = main.settings.tools.media_pin;
        let mut choices = vec![
            (MediaPin::Taskbar, icon!("window"), main.text("media.pin_taskbar")),
            (MediaPin::Screen, icon!("display"), main.text("media.pin_screen")),
        ];
        if used != MediaPin::Off {
            choices.push((MediaPin::Off, icon!("close"), main.text("media.unpin")));
        }
        let note = main.text("media.pin_note");
        let buttons: Vec<_> = choices
            .into_iter()
            .map(|(place, icon, name)| {
                let is_used = place == used;
                let kind = if is_used { ButtonKind::Accent } else { ButtonKind::Plain };
                button(("pin_place", place as usize), kind, Some(icon), name).on_click(
                    cx.listener(move |this, _, _, cx| this.pin_media(place, cx)),
                )
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(8.))
            .px(px(16.))
            .pb(px(12.))
            .child(div().flex().flex_wrap().gap(px(8.)).children(buttons))
            .child(rows::faint(12.).child(note))
    }

    fn pin_media(&mut self, place: MediaPin, cx: &mut Context<Self>) {
        let Some(panel) = self.panel.as_mut().filter(|panel| panel.tool == Tool::Media) else {
            return;
        };
        panel.chooses_pin = false;
        let main = panel.main.clone();
        main.update(cx, |main, cx| {
            if place != MediaPin::Off {
                main.back_up(Kind::Risk, cx);
            }
            main.change_tools(|tools| tools.media_pin = place, cx);
        });
        cx.defer(move |cx| show_pin(&main, cx));
        cx.notify();
    }

    fn large_player(
        &self,
        player: &Player,
        name: SharedString,
        artist: SharedString,
        picture: Option<Arc<Image>>,
        buttons: Div,
    ) -> Div {
        let color = self.light();
        let picture = match picture {
            Some(image) => img(image).size_full().object_fit(ObjectFit::Cover).rounded(corner_size(8.)).into_any_element(),
            None => icon!("media").size(px(40.)).text_color(rgb(color)).into_any_element(),
        };
        let picture = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .size(px(PICTURE))
            .rounded(corner_size(8.))
            .overflow_hidden()
            .bg(shade(0x14))
            .child(picture);
        let progress = (!player.length.is_zero()).then(|| {
            let part = player.position.as_secs_f32() / player.length.as_secs_f32();
            div()
                .flex()
                .items_center()
                .gap(px(9.))
                .child(rows::faint(11.5).child(clock(player.position)))
                .child(meter(part, color).flex_1())
                .child(rows::faint(11.5).child(clock(player.length)))
        });
        let details = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .justify_between()
            .child(
                div()
                    .child(title(16., name).truncate())
                    .child(rows::faint(13.).truncate().child(artist)),
            )
            .children(progress)
            .child(div().flex().justify_center().child(buttons));
        rows::line().h(px(PICTURE + 24.)).items_stretch().py(px(12.)).gap(px(16.)).child(picture).child(details)
    }
}

pub fn media_buttons(
    index: usize,
    player: &Player,
    main: &Entity<MainWindow>,
    playing: &Entity<Playing>,
    cx: &App,
) -> Div {
    let main = main.read(cx);
    let (icon, toggle) = match player.is_playing {
        true => (icon!("pause"), "media.pause"),
        false => (icon!("play"), "media.play"),
    };
    let presses = [
        (icon!("previous"), "media.previous", player.can_previous, Press::Previous),
        (icon, toggle, player.can_toggle, Press::Toggle),
        (icon!("next"), "media.next", player.can_next, Press::Next),
    ];
    let buttons = presses.map(|(icon, name, is_ready, press)| {
        let (id, playing) = (player.id.clone(), playing.clone());
        media_button((name, index), icon, main.text(name), is_ready).when(is_ready, |button| {
            button.on_click(move |_, _, cx| {
                playing.update(cx, |playing, cx| playing.press(id.clone(), press, cx));
            })
        })
    });
    div().flex().flex_shrink_0().gap(px(4.)).children(buttons)
}

fn media_button(
    id: (&'static str, usize),
    icon: Svg,
    text: SharedString,
    is_ready: bool,
) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(text)
        .flex()
        .items_center()
        .justify_center()
        .size(px(32.))
        .rounded(corner_size(7.))
        .child(icon.size(px(17.)).text_color(rgb(highlight_color())))
        .when(!is_ready, |button| button.opacity(0.3))
        .when(is_ready, |button| {
            button
                .tab_index(0)
                .cursor_pointer()
                .hover(|style| style.bg(shade(0x24)))
                .focus_visible(|style| style.bg(shade(0x24)))
        })
}

#[cfg(test)]
mod tests {
    use super::{Duration, clock};

    #[test]
    fn times_are_short() {
        let written = [5, 83, 3725].map(|seconds| clock(Duration::from_secs(seconds)).to_string());
        assert_eq!(written, ["0:05", "1:23", "1:02:05"]);
    }
}
