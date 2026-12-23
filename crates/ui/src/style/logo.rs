use gpui::*;
use std::sync::LazyLock;

const DRAWING: &str = include_str!("../../../../assets/icons/logo-small.svg");
const CORNER: (f32, f32) = (222., 134.);
const SIZE: f32 = 580.;

struct Part {
    corners: Vec<Vec<(f32, f32)>>,
    color: u32,
    line: Option<f32>,
}

static PARTS: LazyLock<Vec<Part>> = LazyLock::new(|| DRAWING.lines().filter_map(read).collect());

pub fn logo(side: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let scale = side / SIZE;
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
                    window.paint_path(path, rgb(part.color));
                }
            }
        },
    )
    .flex_shrink_0()
    .size(px(side))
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
    Some(Part {
        corners,
        color: color("fill").or_else(|| color("stroke"))?,
        line: value("stroke-width").and_then(|width| width.parse().ok()),
    })
}

#[cfg(test)]
mod tests {
    use super::PARTS;

    #[test]
    fn every_part_of_the_logo_is_read() {
        assert_eq!(PARTS.len(), 20);
        assert_eq!(PARTS.iter().filter(|part| part.line.is_some()).count(), 1);
        assert!(PARTS.iter().all(|part| part.corners.iter().all(|shape| shape.len() >= 3)));
    }
}
