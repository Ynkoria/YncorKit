use super::{
    Align, BarStyle, BehaviorStyle, ColorStyle, Fill, Mark, MusicStyle, Part, PartStyle, Place, Shape,
    ShapeStyle, Space, Tint,
};
use super::choice::choices;
use crate::taskbar::visuals::Kind;

choices!(Ready {
    Windows = "windows",
    Ambience = "ambience",
    Through = "through",
    Plain = "plain",
    Pair = "pair",
    Rose = "rose",
    Dock = "dock",
    Concert = "concert",
    Night = "night",
    Game = "game",
});

fn usual() -> BarStyle {
    BarStyle {
        shape: ShapeStyle {
            thickness: 44,
            icon_size: 26,
            sign_size: 15,
            is_bold: true,
            spacing: 6,
            part_gap: 12,
            mark: Mark::Dot,
            separators: true,
            ..ShapeStyle::default()
        },
        parts: PartStyle {
            left: vec![Part::Pins, Part::Apps],
            middle: vec![Part::Media, Part::Music],
            right: vec![Part::Work, Part::Network, Part::Processor, Part::Clock],
            ..PartStyle::default()
        },
        music: MusicStyle { place: Place::Behind, ..MusicStyle::default() },
        ..BarStyle::default()
    }
}

impl Ready {
    pub fn style(self) -> BarStyle {
        let usual = usual();
        match self {
            Self::Windows => BarStyle::default(),
            Self::Ambience => BarStyle {
                color: ColorStyle { fill: Fill::Ambience, ..ColorStyle::default() },
                ..BarStyle::default()
            },
            Self::Through => BarStyle {
                color: ColorStyle { fill: Fill::Clear, ..ColorStyle::default() },
                shape: ShapeStyle { shape: Shape::Islands, gap: 0, corner: 20, ..ShapeStyle::default() },
                behavior: BehaviorStyle { space: Space::Float, ..BehaviorStyle::default() },
                ..BarStyle::default()
            },
            Self::Plain => BarStyle {
                color: ColorStyle { fill: Fill::Theme, opacity: 96, ..usual.color },
                parts: PartStyle {
                    left: vec![Part::Pins],
                    middle: Vec::new(),
                    right: vec![Part::Clock],
                    ..PartStyle::default()
                },
                ..usual
            },
            Self::Pair => BarStyle {
                color: ColorStyle { fill: Fill::Soft, dim: 35, has_border: true, ..usual.color },
                shape: ShapeStyle { shape: Shape::Islands, corner: 100, ..usual.shape },
                parts: PartStyle {
                    left: vec![Part::Pins, Part::Apps],
                    middle: vec![Part::Media, Part::Music],
                    right: vec![Part::Work, Part::Volume, Part::Clock],
                    ..PartStyle::default()
                },
                ..usual
            },
            Self::Rose => BarStyle {
                color: ColorStyle {
                    fill: Fill::Gradient,
                    first: 0x2b2024,
                    second: 0x8d525c,
                    has_light: true,
                    has_border: true,
                    ..usual.color
                },
                shape: ShapeStyle { shape: Shape::Island, corner: 70, ..usual.shape },
                music: MusicStyle { kind: Kind::Wheel, tint: Tint::Rose, width: 96, ..usual.music },
                parts: PartStyle {
                    left: vec![Part::Wheel, Part::Pins],
                    middle: vec![Part::Music, Part::Media],
                    right: vec![Part::Work, Part::Clock],
                    ..PartStyle::default()
                },
                ..usual
            },
            Self::Dock => BarStyle {
                color: ColorStyle { fill: Fill::Soft, dim: 30, has_border: true, ..usual.color },
                shape: ShapeStyle {
                    shape: Shape::Dock,
                    thickness: 62,
                    corner: 62,
                    icon_size: 44,
                    spacing: 6,
                    grows: true,
                    growth: 160,
                    align: Align::Center,
                    ..usual.shape
                },
                parts: PartStyle {
                    left: vec![Part::Pins],
                    middle: vec![Part::Apps],
                    right: Vec::new(),
                    ..PartStyle::default()
                },
                behavior: BehaviorStyle { space: Space::Float, ..BehaviorStyle::default() },
                ..usual
            },
            Self::Concert => BarStyle {
                color: ColorStyle { fill: Fill::Solid, first: 0x141216, opacity: 100, ..usual.color },
                shape: ShapeStyle { thickness: 52, icon_size: 30, ..usual.shape },
                music: MusicStyle { kind: Kind::Silk, place: Place::Behind, opacity: 75, ..usual.music },
                parts: PartStyle {
                    left: vec![Part::Pins],
                    middle: vec![Part::Media],
                    right: vec![Part::Volume, Part::Clock],
                    ..PartStyle::default()
                },
                ..usual
            },
            Self::Night => BarStyle {
                color: ColorStyle {
                    fill: Fill::Solid,
                    first: 0x000000,
                    opacity: 100,
                    own_ink: 0xc98b6a,
                    ink: super::Ink::Own,
                    ..usual.color
                },
                parts: PartStyle {
                    left: vec![Part::Pins],
                    middle: Vec::new(),
                    right: vec![Part::Clock],
                    ..PartStyle::default()
                },
                ..usual
            },
            Self::Game => BarStyle {
                color: ColorStyle { fill: Fill::Solid, first: 0x101114, opacity: 100, ..usual.color },
                shape: ShapeStyle { thickness: 34, icon_size: 20, ..usual.shape },
                parts: PartStyle {
                    left: vec![Part::Pins],
                    middle: Vec::new(),
                    right: vec![Part::Processor, Part::Memory, Part::Network, Part::Clock],
                    ..PartStyle::default()
                },
                ..usual
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ready_style_is_whole_and_different() {
        let styles: Vec<_> = Ready::ALL.iter().map(|ready| ready.style()).collect();
        for (place, style) in styles.iter().enumerate() {
            assert_eq!(style.clone().repaired(), *style);
            assert!(!styles[..place].contains(style));
        }
        assert_eq!(styles[0], BarStyle::default());
    }

    #[test]
    fn the_older_live_color_becomes_the_ambience() {
        let read = BarStyle::read("[color]\nfill = \"live\"\n[shape]\n");
        assert_eq!(read, Some(Ready::Ambience.style()));
    }
}
