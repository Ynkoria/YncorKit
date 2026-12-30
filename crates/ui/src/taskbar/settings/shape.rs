use super::choice::choices;
use serde::{Deserialize, Serialize};
use yncorkit_platform::bar::Edge;

pub const THICKNESS: [u32; 2] = [24, 120];
pub const GAP: [u32; 2] = [0, 24];
pub const ICONS: [u32; 2] = [12, 96];
pub const SIGNS: [u32; 2] = [10, 48];
pub const LETTERS: [u32; 2] = [9, 24];
pub const SPACING: [u32; 2] = [0, 40];
pub const PART_GAP: [u32; 2] = [0, 40];
const AROUND: u32 = 4;
pub const GROWTH: [u32; 2] = [110, 200];

choices!(Shape { Strip = "strip", Island = "island", Islands = "islands", Dock = "dock" });

choices!(Align { Center = "center", Start = "start", End = "end" });

choices!(Mark { Dot = "dot", Line = "line", None = "none" });

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeStyle {
    pub shape: Shape,
    pub edge: Edge,
    pub thickness: u32,
    pub gap: u32,
    pub corner: u32,
    pub align: Align,
    pub fills_width: bool,
    pub icon_size: u32,
    #[serde(rename = "icons", skip_serializing_if = "Option::is_none")]
    pub icon_share: Option<u32>,
    pub sign_size: u32,
    pub letter_size: u32,
    pub is_bold: bool,
    pub spacing: u32,
    pub part_gap: u32,
    pub grows: bool,
    pub growth: u32,
    pub mark: Mark,
    pub names: bool,
    pub separators: bool,
}

impl Default for ShapeStyle {
    fn default() -> Self {
        Self {
            shape: Shape::Strip,
            edge: Edge::Bottom,
            thickness: 48,
            gap: 8,
            corner: 60,
            align: Align::Center,
            fills_width: false,
            icon_size: 24,
            icon_share: None,
            sign_size: 16,
            letter_size: 12,
            is_bold: false,
            spacing: 20,
            part_gap: 0,
            grows: false,
            growth: 150,
            mark: Mark::Line,
            names: true,
            separators: false,
        }
    }
}

impl ShapeStyle {
    pub fn repaired(mut self) -> Self {
        let within = |value: &mut u32, [least, most]: [u32; 2]| *value = (*value).clamp(least, most);
        within(&mut self.thickness, THICKNESS);
        within(&mut self.gap, GAP);
        within(&mut self.corner, [0, 100]);
        if let Some(share) = self.icon_share.take() {
            self.icon_size = self.thickness * share.min(100) / 100;
        }
        within(&mut self.icon_size, ICONS);
        within(&mut self.sign_size, SIGNS);
        within(&mut self.letter_size, LETTERS);
        within(&mut self.part_gap, PART_GAP);
        within(&mut self.spacing, SPACING);
        within(&mut self.growth, GROWTH);
        self
    }

    pub fn floats(&self) -> bool {
        self.shape != Shape::Strip
    }

    pub fn space(&self) -> f32 {
        let gap = if self.floats() { 2 * self.gap } else { 0 };
        (self.thickness + gap) as f32
    }

    pub fn icon_side(&self) -> f32 {
        self.icon_size.min(self.thickness - AROUND) as f32
    }

    pub fn sign_side(&self) -> f32 {
        self.sign_size.min(self.thickness - AROUND) as f32
    }

    pub fn has_two_lines(&self) -> bool {
        self.thickness * 10 >= self.letter_size * 30
    }

    pub fn corner_radius(&self) -> f32 {
        if self.floats() { (self.thickness * self.corner) as f32 / 200. } else { 0. }
    }

    pub fn largest_growth(&self) -> f32 {
        if self.grows { self.growth as f32 / 100. } else { 1. }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_height_and_the_icons_change_alone() {
        let shape = ShapeStyle { thickness: 80, ..ShapeStyle::default() };
        assert_eq!((shape.icon_side(), shape.sign_side()), (24., 16.));
        let low = ShapeStyle { thickness: 26, icon_size: 40, ..ShapeStyle::default() };
        assert_eq!(low.icon_side(), 22.);
    }

    #[test]
    fn an_older_icon_share_keeps_its_size() {
        let old: ShapeStyle = toml::from_str("thickness = 50\nicons = 60").unwrap_or_default();
        let shape = old.repaired();
        assert_eq!((shape.icon_size, shape.icon_share), (30, None));
        assert!(!toml::to_string(&shape).unwrap_or_default().contains("icons"));
    }
}
