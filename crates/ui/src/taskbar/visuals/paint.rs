use super::Ink;
use super::place::Place;
use gpui::*;

#[derive(Clone, Copy, Debug)]
pub enum Paint {
    Plain(Ink),
    Fade { from: [f32; 2], to: [f32; 2], first: Ink, last: Ink },
}

impl From<Ink> for Paint {
    fn from(ink: Ink) -> Self {
        Self::Plain(ink)
    }
}

impl Paint {
    pub fn down(from: f32, to: f32, first: Ink, last: Ink) -> Self {
        Self::Fade { from: [0., from], to: [0., to], first, last }
    }

    pub fn across(from: f32, to: f32, first: Ink, last: Ink) -> Self {
        Self::Fade { from: [from, 0.], to: [to, 0.], first, last }
    }

    pub fn is_seen(&self) -> bool {
        match self {
            Self::Plain(ink) => ink.alpha > 0.003,
            Self::Fade { first, last, .. } => first.alpha.max(last.alpha) > 0.003,
        }
    }

    pub fn on(self, area: Bounds<Pixels>, place: &Place) -> Background {
        let (from, to, first, last) = match self {
            Self::Plain(ink) => return Hsla::from(ink).into(),
            Self::Fade { from, to, first, last } => (place.spot(from), place.spot(to), first, last),
        };
        let way = [to[0] - from[0], to[1] - from[1]];
        let long = way[0].hypot(way[1]);
        let [width, height]: [f32; 2] = [area.size.width.into(), area.size.height.into()];
        if first == last || long < 0.01 || width < 0.01 || height < 0.01 {
            return Hsla::from(last).into();
        }
        let way = way.map(|side| side / long);
        let center: [f32; 2] = [area.center().x.into(), area.center().y.into()];
        let reach = if way[0].abs() > way[1].abs() { width } else { height };
        let part = |spot: [f32; 2]| {
            ((spot[0] - center[0]) * way[0] + (spot[1] - center[1]) * way[1]) / reach + 0.5
        };
        let bent = if width > height { [way[0], way[1] * width / height] } else { [way[0] * height / width, way[1]] };
        let angle = bent[0].atan2(-bent[1]).to_degrees().rem_euclid(360.);
        linear_gradient(angle, linear_color_stop(first, part(from)), linear_color_stop(last, part(to)))
    }
}
