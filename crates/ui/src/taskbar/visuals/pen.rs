use super::paint::Paint;
use super::place::Place;
use super::shape::Shape;
use super::Ink;
use crate::style::app_font;
use gpui::*;

const ROUND_CAPS: StrokeOptions = StrokeOptions {
    line_width: 1.,
    line_cap: LineCap::Round,
    line_join: LineJoin::Round,
    miter_limit: 4.,
};

pub struct Pen<'a> {
    window: &'a mut Window,
    app: &'a mut App,
    place: Place,
}

impl<'a> Pen<'a> {
    pub fn new(window: &'a mut Window, app: &'a mut App, corner: Point<Pixels>) -> Self {
        Self { window, app, place: Place::new(corner) }
    }

    pub fn moved(&mut self, to: [f32; 2], turn: f32, grow: [f32; 2], draw: impl FnOnce(&mut Pen)) {
        let place = self.place.moved(to, turn, grow);
        draw(&mut Pen { window: self.window, app: self.app, place });
    }

    pub fn within(&mut self, area: [f32; 4], draw: impl FnOnce(&mut Pen)) {
        let (place, bounds) = (self.place, self.place.area(area));
        let app = &mut *self.app;
        self.window.with_content_mask(Some(ContentMask { bounds }), |window| {
            draw(&mut Pen { window, app, place });
        });
    }

    pub fn sees(&self, [x, y]: [f32; 2], around: f32) -> bool {
        let area = self.place.area([x - around, y - around, 2. * around, 2. * around]);
        self.window.content_mask().bounds.intersects(&area)
    }

    pub fn rect(&mut self, area: [f32; 4], corner: f32, paint: impl Into<Paint>) {
        let paint = paint.into();
        if !paint.is_seen() || area[2] <= 0. || area[3] <= 0. {
            return;
        }
        if !self.place.is_straight() {
            let mut shape = Shape::default();
            shape.round(area, corner);
            return self.fill(&shape, paint);
        }
        let bounds = self.place.area(area);
        if !self.window.content_mask().bounds.intersects(&bounds) {
            return;
        }
        let most = bounds.size.width.min(bounds.size.height) / 2.;
        let corner = px(corner * self.place.growth()).min(most);
        self.window.paint_quad(fill(bounds, paint.on(bounds, &self.place)).corner_radii(corner));
    }

    pub fn tile(&mut self, area: [f32; 4], ink: Ink) {
        if ink.alpha < 0.003 {
            return;
        }
        let (area, scale) = (self.place.area(area), self.window.scale_factor());
        let snap = |side: Pixels| px((f32::from(side) * scale).round() / scale);
        let (corner, end) = (area.origin, area.bottom_right());
        let area = Bounds::from_corners(
            point(snap(corner.x), snap(corner.y)),
            point(snap(end.x), snap(end.y)),
        );
        self.window.paint_quad(fill(area, Hsla::from(ink)));
    }

    pub fn fading(&mut self, area: [f32; 4], corner: f32, top: Ink, bottom: Ink) {
        self.rect(area, corner, Paint::down(area[1], area[1] + area[3], top, bottom));
    }

    pub fn dot(&mut self, x: f32, y: f32, radius: f32, paint: impl Into<Paint>) {
        self.rect([x - radius, y - radius, radius * 2., radius * 2.], radius, paint);
    }

    pub fn oval(&mut self, middle: [f32; 2], radii: [f32; 2], turn: f32, paint: impl Into<Paint>) {
        let mut shape = Shape::default();
        shape.oval(middle, radii, turn);
        self.fill(&shape, paint);
    }

    pub fn fill(&mut self, shape: &Shape, paint: impl Into<Paint>) {
        let style = PathStyle::Fill(FillOptions { fill_rule: FillRule::NonZero });
        self.finish(shape, style, paint.into());
    }

    pub fn fill_apart(&mut self, shape: &Shape, paint: impl Into<Paint>) {
        let style = PathStyle::Fill(FillOptions { fill_rule: FillRule::EvenOdd });
        self.finish(shape, style, paint.into());
    }

    pub fn trace(&mut self, shape: &Shape, width: f32, paint: impl Into<Paint>) {
        let line_width = width * self.place.growth();
        self.finish(shape, PathStyle::Stroke(StrokeOptions { line_width, ..StrokeOptions::default() }), paint.into());
    }

    pub fn trace_round(&mut self, shape: &Shape, width: f32, paint: impl Into<Paint>) {
        let line_width = width * self.place.growth();
        self.finish(shape, PathStyle::Stroke(StrokeOptions { line_width, ..ROUND_CAPS }), paint.into());
    }

    pub fn ring(&mut self, [x, y, radius]: [f32; 3], width: f32, paint: impl Into<Paint>) {
        let mut shape = Shape::default();
        shape.dot(x, y, radius);
        self.trace(&shape, width, paint);
    }

    pub fn line(&mut self, points: &[[f32; 2]], width: f32, first: Ink, last: Ink) {
        self.trace(&Shape::line_of(points), width, along(points, first, last));
    }

    pub fn curve(&mut self, points: &[[f32; 2]], width: f32, first: Ink, last: Ink) {
        let mut shape = Shape::default();
        shape.smooth(points);
        self.trace(&shape, width, along(points, first, last));
    }

    pub fn shape(&mut self, points: &[[f32; 2]], paint: impl Into<Paint>) {
        self.fill(&Shape::of(points), paint);
    }

    pub fn ribbon(&mut self, upper: &[[f32; 2]], lower: &[[f32; 2]], first: Ink, last: Ink) {
        let mut shape = Shape::default();
        shape.smooth(upper).smooth(lower).close();
        self.fill(&shape, along(upper, first, last));
    }

    pub fn hill(&mut self, points: &[[f32; 2]], floor: f32, top: Ink, bottom: Ink) {
        let ([Some(first), Some(last)], true) = ([points.first(), points.last()], points.len() > 1) else {
            return;
        };
        let highest = points.iter().fold(floor, |high, [_, y]| high.min(*y));
        let mut shape = Shape::default();
        shape.smooth(points).line(last[0], floor).line(first[0], floor).close();
        self.fill(&shape, Paint::down(highest, floor, top, bottom));
    }

    pub fn blade(&mut self, foot: [f32; 2], bend: [f32; 2], tip: [f32; 2], width: f32, ink: Ink) {
        let mut shape = Shape::default();
        shape
            .go(foot[0] - width, foot[1])
            .bend([bend[0] - width * 0.5, bend[1]], tip)
            .bend([bend[0] + width, bend[1]], [foot[0] + width, foot[1]])
            .close();
        self.fill(&shape, ink);
    }

    pub fn word(&mut self, text: &str, middle: [f32; 2], size: f32, ink: Ink) {
        let size = px(size * self.place.growth());
        let run = TextRun {
            len: text.len(),
            font: Font { weight: FontWeight::SEMIBOLD, ..app_font() },
            color: ink.into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line = self.window.text_system().shape_line(text.to_owned().into(), size, &[run], None);
        let (middle, tall) = (self.place.point(middle), size * 1.4);
        let corner = point(middle.x - line.width() / 2., middle.y - tall / 2.);
        let _ = line.paint(corner, tall, TextAlign::Left, None, self.window, self.app);
    }

    fn finish(&mut self, shape: &Shape, style: PathStyle, paint: Paint) {
        if shape.is_empty() || !paint.is_seen() {
            return;
        }
        let around = if let PathStyle::Stroke(options) = &style { options.line_width / 2. } else { 0. };
        let mut path = PathBuilder::default().with_style(style);
        let area = shape.follow(&mut path, &self.place).area(around);
        if !self.window.content_mask().bounds.intersects(&area) {
            return;
        }
        if let Ok(path) = path.build() {
            let color = paint.on(area, &self.place);
            self.window.paint_path(path, color);
        }
    }
}

fn along(points: &[[f32; 2]], first: Ink, last: Ink) -> Paint {
    match (points.first(), points.last()) {
        (Some(from), Some(to)) if first != last => Paint::across(from[0], to[0], first, last),
        _ => first.into(),
    }
}
