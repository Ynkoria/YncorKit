use super::picks::Pick;
use super::rows::{Range, aside, chips, row, rows};
use crate::main_window::{Hue, MainWindow};
use crate::style::*;
use crate::taskbar::settings::{
    AtRest, BRIGHTNESS, DELAY, Held, Mood, MusicStyle, RATES, SPEED, Saving, Tint, VIVIDNESS,
};
use gpui::prelude::*;
use gpui::*;
use yncorkit_audio::Emphasis;

const OPACITY: Range = Range::new("decor_opacity", [20, 100], 5, "percent");
const LIGHT: Range = Range::new("brightness", BRIGHTNESS, 5, "percent");
const VIVID: Range = Range::new("vividness", VIVIDNESS, 5, "percent");
const DRIFT: Range = Range::new("drift", [0, 100], 5, "percent");
const SENSITIVITY: Range = Range::new("sensitivity", [10, 100], 5, "percent");
const SMOOTHNESS: Range = Range::new("smoothness", [0, 100], 5, "percent");
const PACE: Range = Range::new("speed", SPEED, 10, "percent");
const LATE: Range = Range::new("delay", DELAY, 10, "ms");
pub const TILE: [f32; 2] = [128., 92.];
const NAME: f32 = 26.;
pub const PICTURE: [f32; 2] = [TILE[0] - 2., TILE[1] - NAME];

fn own_mood<S: Held>(held: &mut S) -> &mut MusicStyle {
    held.music().mood = Mood::Own;
    held.music()
}

impl MainWindow {
    pub fn decor_colors<S: Held + Clone>(
        &self,
        music: &MusicStyle,
        hues: [Hue; 3],
        cx: &mut Context<Self>,
    ) -> Div {
        let tints: Vec<_> = Tint::ALL.iter().copied().filter(|tint| *tint != Tint::Above).collect();
        let own = (music.tint == Tint::Own).then(|| {
            let names = ["first_color", "second_color", "third_color"];
            let buttons = hues.into_iter().zip(names).map(|(hue, name)| self.hue_button(hue, name, cx));
            row(self.text("taskbar.colors"), chips().justify_end().children(buttons.collect::<Vec<_>>()))
        });
        let set = |held: &mut S, wanted| held.music().tint = wanted;
        let list = rows()
            .child(self.held_choices("tint", &tints, Tint::name, music.tint, set, cx))
            .children(own)
            .children(self.hue_card(&hues, cx))
            .child(self.held_slider(&OPACITY, |held: &mut S| &mut held.music().opacity, cx));
        if !self.bar.shows_more {
            return list;
        }
        list.child(self.held_slider(&LIGHT, |held: &mut S| &mut held.music().brightness, cx))
            .child(self.held_slider(&VIVID, |held: &mut S| &mut held.music().vividness, cx))
            .child(self.held_slider(&DRIFT, |held: &mut S| &mut held.music().drift, cx))
            .child(self.held_switch("reversed", |held: &mut S| &mut held.music().is_reversed, cx))
    }

    pub fn decor_motion<S: Held + Clone>(
        &self,
        music: &MusicStyle,
        is_private: fn(&mut S) -> &mut bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let set_mood = |held: &mut S, mood| held.music().choose_mood(mood);
        let list = rows()
            .child(self.held_choices("mood", Mood::ALL, Mood::name, music.mood, set_mood, cx))
            .child(self.held_slider(&PACE, |held: &mut S| &mut held.music().speed, cx))
            .child(self.held_switch("is_private", is_private, cx));
        if !self.bar.shows_more {
            return list;
        }
        let rates = RATES.map(|rate| {
            let text = self.counted_text("taskbar.rate", rate as usize);
            Pick::new(text, music.rate == rate, move |this, cx| {
                this.change_held(|held: &mut S| held.music().rate = rate, cx);
            })
        });
        let rates = self.picker("rate", "taskbar.rates", rates.into(), cx);
        let set_rest = |held: &mut S, wanted| held.music().at_rest = wanted;
        let set_saving = |held: &mut S, wanted| held.music().on_battery = wanted;
        let set_emphasis = |held: &mut S, wanted| held.music().emphasis = wanted;
        list.child(self.held_slider(&SENSITIVITY, |held: &mut S| &mut own_mood(held).sensitivity, cx))
            .child(self.held_slider(&SMOOTHNESS, |held: &mut S| &mut own_mood(held).smoothness, cx))
            .child(self.held_choices("emphasis", &Emphasis::ALL, Emphasis::name, music.emphasis, set_emphasis, cx))
            .child(aside(self.text("taskbar.rates"), rates))
            .child(self.held_slider(&LATE, |held: &mut S| &mut held.music().delay, cx))
            .child(self.held_choices("at_rest", AtRest::ALL, AtRest::name, music.at_rest, set_rest, cx))
            .child(self.held_choices("on_battery", Saving::ALL, Saving::name, music.on_battery, set_saving, cx))
            .child(muted(12.5).child(self.text("taskbar.music_privacy")))
    }

    pub fn decor_variants(
        &self,
        names: &str,
        used: u32,
        choose: impl Fn(&mut Self, u32, &mut Context<Self>) + Copy + 'static,
        cx: &mut Context<Self>,
    ) -> Div {
        let names = self.text(names);
        let variants = names.split(" / ").zip(0..).map(|(name, variant)| {
            Pick::new(name.to_owned().into(), used == variant, move |this, cx| choose(this, variant, cx))
        });
        aside(self.text("taskbar.variants"), self.picker("variant", "taskbar.variants", variants.collect(), cx))
    }

    pub fn decor_tile(
        &self,
        id: (&'static str, usize),
        text: SharedString,
        picture: Div,
        is_used: bool,
        choose: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let border = if is_used { rgb(highlight_color()).into() } else { line_color() };
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(text.clone())
            .aria_toggled(if is_used { Toggled::True } else { Toggled::False })
            .tab_index(0)
            .flex()
            .flex_col()
            .w(px(TILE[0]))
            .h(px(TILE[1]))
            .overflow_hidden()
            .rounded(corner_size(9.))
            .border_1()
            .border_color(border)
            .bg(rgb(0x17161b))
            .cursor_pointer()
            .hover(|style| style.border_color(faded(highlight_color(), 0xa0)))
            .focus_visible(|style| style.border_color(rgb(text_color())))
            .child(div().relative().flex_1().min_h_0().child(picture))
            .child(
                div()
                    .px(px(8.))
                    .py(px(4.))
                    .truncate()
                    .text_size(font_size(12.))
                    .text_color(rgb(if is_used { highlight_color() } else { 0xd6d5d8 }))
                    .child(text),
            )
            .on_click(cx.listener(move |this, _, _, cx| choose(this, cx)))
    }
}
