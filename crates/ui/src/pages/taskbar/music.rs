use super::picks::Pick;
use super::rows::{Range, aside, chips, row, rows};
use crate::main_window::{Hue, MainWindow};
use crate::style::*;
use crate::taskbar::settings::{
    AtRest, BRIGHTNESS, BarStyle, DELAY, Mood, MusicStyle, Part, Place, RATES, SPEED, Saving, Side, Tint, VIVIDNESS, WIDTH,
};
use crate::taskbar::visuals::{Group, Kind};
use gpui::prelude::*;
use gpui::*;
use yncorkit_audio::Emphasis;

const SENSITIVITY: Range = Range::new("sensitivity", [10, 100], 5, "percent");
const SMOOTHNESS: Range = Range::new("smoothness", [0, 100], 5, "percent");
const LIGHT: Range = Range::new("brightness", BRIGHTNESS, 5, "percent");
const VIVID: Range = Range::new("vividness", VIVIDNESS, 5, "percent");
const DRIFT: Range = Range::new("drift", [0, 100], 5, "percent");
const PACE: Range = Range::new("speed", SPEED, 10, "percent");
const WIDE: Range = Range::new("music_width", WIDTH, 10, "px");
const OPACITY: Range = Range::new("music_opacity", [20, 100], 5, "percent");
const LATE: Range = Range::new("delay", DELAY, 10, "ms");
const TILE: [f32; 2] = [128., 74.];
const HUES: [(Hue, &str); 3] =
    [(Hue::MusicFirst, "first_color"), (Hue::MusicSecond, "second_color"), (Hue::MusicThird, "third_color")];

fn own_mood(style: &mut BarStyle) -> &mut MusicStyle {
    style.music.mood = Mood::Own;
    &mut style.music
}

impl MainWindow {
    pub fn bar_music(&self, cx: &mut Context<Self>) -> Div {
        let music = &self.settings.taskbar.style.music;
        let list = rows()
            .children(self.show_music(cx))
            .child(self.kind_picker(cx))
            .child(self.variant_picker(cx))
            .child(self.tint_picker(cx))
            .children(self.hue_card(&HUES.map(|(hue, _)| hue), cx))
            .child(self.bar_choices("mood", Mood::ALL, Mood::name, music.mood, |style, mood| style.music.choose_mood(mood), cx))
            .child(self.bar_choices("place", Place::ALL, Place::name, music.place, |style, place| style.music.place = place, cx));
        if self.bar.shows_more { self.more_music(list, cx) } else { list }
    }

    fn show_music(&self, cx: &mut Context<Self>) -> Option<Div> {
        let style = &self.settings.taskbar.style;
        if style.parts.has(Part::Music) || style.music.place == Place::Behind {
            return None;
        }
        let text = self.text("taskbar.show_music");
        let add = button("add_music", ButtonKind::Primary, Some(icon!("add")), text).on_click(cx.listener(
            |this, _, _, cx| this.change_style(|style| style.parts.put(Part::Music, Some(Side::Middle)), cx),
        ));
        Some(div().flex().child(add))
    }

    fn kind_picker(&self, cx: &mut Context<Self>) -> Div {
        let shown = self.bar.group.unwrap_or(self.settings.taskbar.style.music.kind.group());
        let groups = Group::ALL.iter().map(|group| {
            let (group, text) = (*group, self.text(&format!("taskbar.family.{}", group.name())));
            Pick::new(text, group == shown, move |this, _| this.bar.group = Some(group))
        });
        let groups = self.picker("music_group", "taskbar.families", groups.collect(), cx);
        let kinds = Kind::ALL.iter().filter(|kind| kind.group() == shown);
        let kinds: Vec<_> = kinds.map(|kind| self.kind_tile(*kind, cx)).collect();
        div()
            .flex()
            .flex_col()
            .gap(px(11.))
            .child(aside(self.text("taskbar.families"), groups))
            .child(div().flex().flex_wrap().gap(px(9.)).children(kinds))
    }

    fn variant_picker(&self, cx: &mut Context<Self>) -> Div {
        let music = &self.settings.taskbar.style.music;
        let names = self.text(&format!("taskbar.variant_of.{}", music.kind.name()));
        let variants = names.split(" / ").zip(0..).map(|(name, variant)| {
            Pick::new(name.to_owned().into(), music.variant == variant, move |this, cx| {
                this.change_style(|style| style.music.variant = variant, cx);
            })
        });
        aside(self.text("taskbar.variants"), self.picker("variant", "taskbar.variants", variants.collect(), cx))
    }

    fn tint_picker(&self, cx: &mut Context<Self>) -> Div {
        let music = &self.settings.taskbar.style.music;
        let own = (music.tint == Tint::Own).then(|| {
            let hues = HUES.map(|(hue, name)| self.hue_button(hue, name, cx));
            row(self.text("taskbar.colors"), chips().justify_end().children(hues))
        });
        let set = |style: &mut BarStyle, wanted| style.music.tint = wanted;
        rows().child(self.bar_choices("tint", Tint::ALL, Tint::name, music.tint, set, cx)).children(own)
    }

    fn more_music(&self, list: Div, cx: &mut Context<Self>) -> Div {
        let music = &self.settings.taskbar.style.music;
        let rates = RATES.map(|rate| {
            let text = self.counted_text("taskbar.rate", rate as usize);
            Pick::new(text, music.rate == rate, move |this, cx| {
                this.change_style(|style| style.music.rate = rate, cx);
            })
        });
        let rates = self.picker("rate", "taskbar.rates", rates.into(), cx);
        let set_rest = |style: &mut BarStyle, wanted| style.music.at_rest = wanted;
        let set_saving = |style: &mut BarStyle, wanted| style.music.on_battery = wanted;
        let set_emphasis = |style: &mut BarStyle, wanted| style.music.emphasis = wanted;
        list.child(self.bar_switch("reversed", |style| &mut style.music.is_reversed, cx))
            .child(self.bar_slider(&LIGHT, |style| &mut style.music.brightness, cx))
            .child(self.bar_slider(&VIVID, |style| &mut style.music.vividness, cx))
            .child(self.bar_slider(&DRIFT, |style| &mut style.music.drift, cx))
            .child(self.bar_slider(&OPACITY, |style| &mut style.music.opacity, cx))
            .child(self.bar_slider(&SENSITIVITY, |style| &mut own_mood(style).sensitivity, cx))
            .child(self.bar_slider(&SMOOTHNESS, |style| &mut own_mood(style).smoothness, cx))
            .child(self.bar_slider(&PACE, |style| &mut style.music.speed, cx))
            .child(self.bar_slider(&WIDE, |style| &mut style.music.width, cx))
            .child(self.bar_choices("emphasis", &Emphasis::ALL, Emphasis::name, music.emphasis, set_emphasis, cx))
            .child(aside(self.text("taskbar.rates"), rates))
            .child(self.bar_slider(&LATE, |style| &mut style.music.delay, cx))
            .child(self.bar_switch("changes", |style| &mut style.music.changes, cx))
            .child(self.bar_choices("at_rest", AtRest::ALL, AtRest::name, music.at_rest, set_rest, cx))
            .child(self.bar_choices("on_battery", Saving::ALL, Saving::name, music.on_battery, set_saving, cx))
            .child(muted(12.5).child(self.text("taskbar.music_privacy")))
    }

    fn kind_tile(&self, kind: Kind, cx: &mut Context<Self>) -> Stateful<Div> {
        let is_used = self.settings.taskbar.style.music.kind == kind;
        let text = self.text(&format!("taskbar.kind.{}", kind.name()));
        let picture = self.bar.stills.borrow_mut().paint(kind);
        let border = if is_used { rgb(highlight_color()).into() } else { line_color() };
        div()
            .id(("kind", kind as usize))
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
            .child(div().flex_1().min_h_0().child(picture))
            .child(
                div()
                    .px(px(8.))
                    .py(px(4.))
                    .truncate()
                    .text_size(font_size(12.))
                    .text_color(rgb(if is_used { highlight_color() } else { 0xd6d5d8 }))
                    .child(text),
            )
            .on_hover(cx.listener(move |this, is_over: &bool, _, cx| {
                let tried = is_over.then_some(kind);
                this.bar.preview.update(cx, |preview, cx| preview.try_kind(tried, cx));
            }))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.change_style(|style| style.music.choose_kind(kind), cx);
            }))
    }
}
