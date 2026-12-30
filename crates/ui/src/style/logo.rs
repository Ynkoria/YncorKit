use gpui::*;
use std::sync::LazyLock;
use super::colors::logo_shades;
use yncorkit_colors::{Color, Oklch};

const DRAWING: &str = include_str!("../../../../assets/icons/logo-small.svg");
const CORNER: (f32, f32) = (222., 134.);
const SIZE: f32 = 580.;
const LIGHT_FOLLOWED: f32 = 0.6;
const DESIGN_HIGHLIGHT: u32 = 0xe5b5aa;
const METAL: u32 = 0xd49d88;
const SHADES: [u32; 6] = [0xecc0ab, METAL, 0xc98a76, 0xa9695a, 0x45403e, 0x2b2827];
const METALS: usize = 4;

pub type Shades = [u32; SHADES.len()];

struct Part {
    corners: Vec<Vec<(f32, f32)>>,
    shade: usize,
    line: Option<f32>,
}

static PARTS: LazyLock<Vec<Part>> = LazyLock::new(|| DRAWING.lines().filter_map(read).collect());

pub fn logo(side: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let scale = side / SIZE;
            let shades = logo_shades();
            for part in PARTS.iter() {
                let mut path = part.line.map_or_else(PathBuilder::fill, |width| {
                    PathBuilder::stroke(px((width * scale).max(0.6)))
                });
                for shape in &part.corners {
                    for (index, (x, y)) in shape.iter().enumerate() {
                        let at = point(px((x - CORNER.0) * scale), px((y - CORNER.1) * scale));
                        if index == 0 {
                            path.move_to(bounds.origin + at);
                        } else {
                            path.line_to(bounds.origin + at);
                        }
                    }
                    path.close();
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, rgb(shades[part.shade]));
                }
            }
        },
    )
    .flex_shrink_0()
    .size(px(side))
}

pub fn shades(highlight: u32, is_design: bool) -> Shades {
    if is_design {
        return SHADES;
    }
    let [wanted, design, metal] =
        [highlight, DESIGN_HIGHLIGHT, METAL].map(|color| Oklch::from(Color::from(color)));
    let strength = wanted.chroma / metal.chroma;
    let lighter = (wanted.light - design.light) * LIGHT_FOLLOWED;
    std::array::from_fn(|index| {
        let shade = Oklch::from(Color::from(SHADES[index]));
        let lighter = if index < METALS { lighter } else { 0. };
        let color = Oklch {
            light: (shade.light + lighter).clamp(0., 1.),
            chroma: shade.chroma * strength,
            hue: wanted.hue,
        };
        Color::from(color).number()
    })
}

fn read(line: &str) -> Option<Part> {
    let value = |name: &str| line.split(&format!(" {name}=\"")).nth(1)?.split('"').next();
    let color = |name| u32::from_str_radix(value(name)?.strip_prefix('#')?, 16).ok();
    let corners = value("d")?
        .split(['M', 'z'])
        .map(|shape| {
            let numbers: Vec<f32> = shape.split_whitespace().filter_map(|n| n.parse().ok()).collect();
            numbers.as_chunks::<2>().0.iter().map(|[x, y]| (*x, *y)).collect::<Vec<_>>()
        })
        .filter(|shape| !shape.is_empty())
        .collect();
    let color = color("fill").or_else(|| color("stroke"))?;
    Some(Part {
        corners,
        shade: SHADES.iter().position(|shade| *shade == color)?,
        line: value("stroke-width").and_then(|width| width.parse().ok()),
    })
}

#[cfg(test)]
mod tests {
    use super::{METALS, PARTS, SHADES, shades};
    use yncorkit_colors::{Color, Oklch};

    #[test]
    fn every_part_of_the_logo_is_read() {
        assert_eq!(PARTS.len(), 20);
        assert_eq!(PARTS.iter().filter(|part| part.line.is_some()).count(), 1);
        assert!(PARTS.iter().all(|part| part.corners.iter().all(|shape| shape.len() >= 3)));
    }

    #[test]
    fn the_logo_takes_the_color_and_keeps_its_light_and_shadow() {
        assert_eq!(shades(0xe5b5aa, true), SHADES);
        for highlight in [0xd4ad58, 0xb1b1b6, 0xe04ccd, 0x2f6a86, 0xffff33, 0x8f8fff] {
            let shown = shades(highlight, false).map(|color| Oklch::from(Color::from(color)));
            let steps = shown[..METALS].windows(2);
            assert!(steps.into_iter().all(|pair| pair[0].light > pair[1].light + 0.02));
            assert!(shown[METALS - 1].light > shown[METALS].light + 0.02);
            let wanted = Oklch::from(Color::from(highlight));
            let turn = (shown[1].hue - wanted.hue + 180.).rem_euclid(360.) - 180.;
            assert!(wanted.chroma < 0.02 || turn.abs() < 6., "{highlight:06x} {turn}");
        }
    }
}
