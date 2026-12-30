use serde::{Deserialize, Serialize};
use yncorkit_platform::elements::Area;
use yncorkit_platform::screen::Capture;

const TOLERANCE: u8 = 14;

pub type Spot = [i32; 2];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RulerMode {
    #[default]
    Auto,
    Line,
    Area,
    Space,
    Angle,
}

impl RulerMode {
    pub const ALL: [Self; 5] = [Self::Auto, Self::Line, Self::Area, Self::Space, Self::Angle];

    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Line => "line",
            Self::Area => "area",
            Self::Space => "space",
            Self::Angle => "angle",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RulerUnit {
    #[default]
    Pixels,
    Centimeters,
    Inches,
}

impl RulerUnit {
    pub const ALL: [Self; 3] = [Self::Pixels, Self::Centimeters, Self::Inches];

    pub fn name(self) -> &'static str {
        match self {
            Self::Pixels => "px",
            Self::Centimeters => "cm",
            Self::Inches => "in",
        }
    }
}

pub struct Writer<'a> {
    pub unit: RulerUnit,
    pub dots_per_inch: Option<f32>,
    pub decimal: &'a str,
}

impl Writer<'_> {
    fn scale(&self) -> Option<f32> {
        let dots = self.dots_per_inch?;
        match self.unit {
            RulerUnit::Pixels => None,
            RulerUnit::Centimeters => Some(2.54 / dots),
            RulerUnit::Inches => Some(1. / dots),
        }
    }

    fn number(&self, pixels: f32) -> String {
        match self.scale() {
            Some(scale) => format!("{:.2}", pixels * scale).replace('.', self.decimal),
            None => format!("{pixels:.0}"),
        }
    }

    fn unit(&self) -> &'static str {
        self.scale().map_or(RulerUnit::Pixels, |_| self.unit).name()
    }

    fn length(&self, pixels: f32) -> String {
        format!("{} {}", self.number(pixels), self.unit())
    }

    fn sides(&self, width: i32, height: i32) -> String {
        format!("{} × {}", self.number(width as f32), self.length(height as f32))
    }

    fn angle(&self, degrees: f32) -> String {
        format!("{degrees:.1}°").replace('.', self.decimal)
    }

    pub fn write(&self, measure: &Measure) -> String {
        match *measure {
            Measure::Area([_, _, width, height]) => self.sides(width, height),
            Measure::Space(_, [left, top, right, bottom]) => self.sides(right - left, bottom - top),
            Measure::Angle([first, corner, last]) => self.angle(between(first, corner, last)),
            Measure::Line(from, to) => {
                let (across, down) = ((to[0] - from[0]) as f32, (to[1] - from[1]) as f32);
                let length = self.length(across.hypot(down));
                if across == 0. || down == 0. {
                    return length;
                }
                let slope = down.abs().atan2(across.abs()).to_degrees();
                format!("{length}  •  {}", self.angle(slope))
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Measure {
    Area(Area),
    Line(Spot, Spot),
    Space(Spot, Area),
    Angle([Spot; 3]),
}

impl Measure {
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Area([_, _, width, height]) => *width == 0 || *height == 0,
            Self::Line(from, to) => from == to,
            Self::Space(..) => false,
            Self::Angle([first, corner, last]) => first == corner || last == corner,
        }
    }

    pub fn nudge(&mut self, [across, down]: Spot) {
        match self {
            Self::Area([_, _, width, height]) => {
                *width = (*width + across).max(1);
                *height = (*height + down).max(1);
            }
            Self::Line(_, end) | Self::Angle([_, _, end]) => {
                *end = [end[0] + across, end[1] + down];
            }
            Self::Space(..) => {}
        }
    }
}

pub fn area_between(from: Spot, to: Spot) -> Area {
    let [left, top] = [from[0].min(to[0]), from[1].min(to[1])];
    [left, top, from[0].abs_diff(to[0]) as i32, from[1].abs_diff(to[1]) as i32]
}

pub fn straightened(from: Spot, to: Spot) -> Spot {
    if from[0].abs_diff(to[0]) > from[1].abs_diff(to[1]) {
        [to[0], from[1]]
    } else {
        [from[0], to[1]]
    }
}

fn between(first: Spot, corner: Spot, last: Spot) -> f32 {
    let direction = |spot: Spot| {
        ((spot[1] - corner[1]) as f32).atan2((spot[0] - corner[0]) as f32).to_degrees()
    };
    let turn = (direction(first) - direction(last)).abs();
    turn.min(360. - turn)
}

pub fn space_at(capture: &Capture, at: Spot) -> Option<Area> {
    let start = capture.color_at(at[0], at[1])?;
    let reach = |across: i32, down: i32| {
        (1..)
            .take_while(|step| {
                capture
                    .color_at(at[0] + across * step, at[1] + down * step)
                    .is_some_and(|color| is_near(color, start))
            })
            .count() as i32
    };
    let [left, top] = [at[0] - reach(-1, 0), at[1] - reach(0, -1)];
    Some([left, top, at[0] + reach(1, 0) + 1, at[1] + reach(0, 1) + 1])
}

fn is_near(first: [u8; 3], second: [u8; 3]) -> bool {
    first.into_iter().zip(second).all(|(first, second)| first.abs_diff(second) <= TOLERANCE)
}

pub fn gaps(first: Area, second: Area) -> Vec<(Spot, Spot)> {
    let end = |area: Area, axis: usize| area[axis] + area[axis + 2];
    let gap = |axis: usize| {
        if end(first, axis) < second[axis] {
            Some((end(first, axis), second[axis]))
        } else if end(second, axis) < first[axis] {
            Some((end(second, axis), first[axis]))
        } else {
            None
        }
    };
    let middle = |axis: usize| {
        let (from, to) = (first[axis].max(second[axis]), end(first, axis).min(end(second, axis)));
        if from < to { (from + to) / 2 } else { second[axis] + second[axis + 2] / 2 }
    };
    let across = gap(0).map(|(from, to)| ([from, middle(1)], [to, middle(1)]));
    let down = gap(1).map(|(from, to)| ([middle(0), from], [middle(0), to]));
    across.into_iter().chain(down).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PIXELS: Writer = Writer { unit: RulerUnit::Pixels, dots_per_inch: None, decimal: "," };

    #[test]
    fn every_kind_is_written_with_its_unit() {
        assert_eq!(PIXELS.write(&Measure::Area([5, 5, 640, 360])), "640 × 360 px");
        assert_eq!(PIXELS.write(&Measure::Line([0, 0], [120, 0])), "120 px");
        assert_eq!(PIXELS.write(&Measure::Line([0, 0], [30, -30])), "42 px  •  45,0°");
        assert_eq!(PIXELS.write(&Measure::Space([9, 9], [4, 2, 24, 12])), "20 × 10 px");
        assert_eq!(PIXELS.write(&Measure::Angle([[9, 0], [0, 0], [0, 9]])), "90,0°");
        assert_eq!(PIXELS.write(&Measure::Angle([[-9, 1], [0, 0], [-9, -1]])), "12,7°");
    }

    #[test]
    fn real_lengths_need_a_known_screen() {
        let mut writer = Writer { unit: RulerUnit::Centimeters, dots_per_inch: Some(100.), ..PIXELS };
        assert_eq!(writer.write(&Measure::Line([0, 0], [100, 0])), "2,54 cm");
        writer.dots_per_inch = None;
        assert_eq!(writer.write(&Measure::Line([0, 0], [100, 0])), "100 px");
    }

    #[test]
    fn the_space_ends_where_the_color_changes() {
        let mut pixels = vec![20; 10 * 6 * 4];
        for (x, y) in [(1, 2), (8, 2), (4, 0), (4, 5)] {
            pixels[(y * 10 + x) * 4] = 200;
        }
        let capture = Capture { width: 10, height: 6, pixels };
        assert_eq!(space_at(&capture, [4, 2]), Some([2, 1, 8, 5]));
        assert_eq!(space_at(&capture, [40, 2]), None);
    }

    #[test]
    fn gaps_are_measured_on_the_sides_that_do_not_meet() {
        let gaps = gaps([0, 0, 100, 40], [130, 20, 50, 40]);
        assert_eq!(gaps, vec![([100, 30], [130, 30])]);
        assert_eq!(super::gaps([0, 0, 10, 10], [20, 30, 10, 10]).len(), 2);
        assert!(super::gaps([0, 0, 50, 50], [10, 10, 5, 5]).is_empty());
    }

    #[test]
    fn a_line_can_be_kept_straight_and_moved_by_a_pixel() {
        assert_eq!(straightened([0, 0], [50, 9]), [50, 0]);
        assert_eq!(straightened([0, 0], [5, 9]), [0, 9]);
        let mut line = Measure::Line([0, 0], [50, 0]);
        line.nudge([-1, 0]);
        assert_eq!(line, Measure::Line([0, 0], [49, 0]));
        assert_eq!(area_between([50, 9], [10, 20]), [10, 9, 40, 11]);
    }
}
