mod active;
mod cards;
mod contents;
mod corners;
mod decor;
mod frame;
mod ground;
mod heading;
mod looks;
mod music;
mod picks;
mod quick;
mod rows;
mod size;
mod stage;

use crate::main_window::MainWindow;
use crate::style::*;
use crate::taskbar::Half;
use crate::taskbar::settings::{Part, Place};
use cards::{card, pair, section_title};
use gpui::prelude::*;
use gpui::*;
use picks::Section;

type Contents = [fn(&MainWindow, &mut Context<MainWindow>) -> Div; 3];

impl MainWindow {
    pub fn taskbar_page(&self, area: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let area = area.gap(px(10.)).child(self.bar_heading(cx)).child(self.bar_stage(cx));
        let heading = |name: &str| section_title(self.text(&format!("taskbar.look.{name}")));
        let area = area.child(heading("sizes"));
        let (area, sections) = match self.bar.half {
            None => {
                let area = area
                    .child(pair(self.size_card(cx), self.ground_card(cx)))
                    .child(heading("contents"))
                    .child(pair(self.active_card(cx), self.quick_card(cx)));
                (area, self.bar_sections())
            }
            Some(half) => {
                let (basics, places, contents): (_, _, Contents) = match half {
                    Half::Corners => (
                        self.corner_basics(cx),
                        self.corner_places(cx),
                        [Self::corner_models, Self::corner_colors, Self::corner_motion],
                    ),
                    Half::Frame => (
                        self.frame_basics(cx),
                        self.frame_places(cx),
                        [Self::frame_models, Self::frame_colors, Self::frame_motion],
                    ),
                };
                let name = if half == Half::Corners { "corners" } else { "frame" };
                let icon = if half == Half::Corners { icon!("corners") } else { icon!("frame") };
                let places = div().flex().flex_col().gap(px(14.)).child(places).child(self.more_button(cx));
                let left = card(icon, self.text(&format!("taskbar.tab.{name}")), basics);
                let right = card(icon!("ruler"), self.text("taskbar.tab.size"), places);
                (area.child(pair(left, right)), self.decor_sections(contents))
            }
        };
        let sections: Vec<_> = sections.into_iter().map(|section| self.folded(section, cx)).collect();
        area.child(heading("others"))
            .child(div().flex().flex_col().flex_shrink_0().gap(px(8.)).children(sections))
            .child(muted(12.5).flex_shrink_0().child(self.text("taskbar.safe_note")))
    }

    fn bar_sections(&self) -> Vec<Section> {
        let bar = &self.settings.taskbar;
        let style = &bar.style;
        let named = |group: &str, name: &str| self.text(&format!("taskbar.{group}.{name}"));
        let shape = [named("shape", style.shape.shape.name()), named("edge", style.shape.edge.name())];
        let count: usize = [&style.parts.left, &style.parts.middle, &style.parts.right].map(Vec::len).iter().sum();
        let has_music = style.parts.has(Part::Music) || style.music.place == Place::Behind;
        let music = if has_music { named("kind", style.music.kind.name()) } else { self.text("taskbar.is_closed") };
        let section = |id, icon, name, summary, has_more, content| Section { id, icon, name, summary, has_more, content };
        vec![
            section("part_section", icon!("list"), "parts", count.to_string().into(), false, Self::bar_parts),
            section("color_section", icon!("palette"), "colors", named("fill", style.color.fill.name()), true, Self::bar_colors),
            section("shape_section", icon!("space"), "shape", shape.join(", ").into(), true, Self::bar_shape),
            section("music_section", icon!("media"), "music", music, true, Self::bar_music),
            section("behavior_section", icon!("sliders"), "behavior", named("space", style.behavior.space.name()), false, Self::bar_behavior),
            section("saved_section", icon!("bookmark"), "saved", bar.saved.len().to_string().into(), false, Self::bar_saved),
        ]
    }

    fn decor_sections(&self, contents: Contents) -> Vec<Section> {
        let half = self.bar.half;
        let bar = &self.settings.taskbar;
        let (music, model) = if half == Some(Half::Frame) {
            (&bar.frame.music, self.text(&format!("taskbar.figure.{}", bar.frame.figure.name())))
        } else {
            let model = bar.corners.of(self.bar.nook).model;
            (&bar.corners.music, self.text(&format!("taskbar.model.{}", model.name())))
        };
        let tint = self.text(&format!("taskbar.tint.{}", music.tint.name()));
        let mood = self.text(&format!("taskbar.mood.{}", music.mood.name()));
        let [models, colors, motion] = contents;
        let section = |id, icon, name, summary, has_more, content| Section { id, icon, name, summary, has_more, content };
        vec![
            section("model_section", icon!("grid"), "model", model, false, models),
            section("tint_section", icon!("palette"), "colors", tint, true, colors),
            section("motion_section", icon!("pulse"), "motion", mood, true, motion),
        ]
    }
}

#[cfg(test)]
mod tests;
