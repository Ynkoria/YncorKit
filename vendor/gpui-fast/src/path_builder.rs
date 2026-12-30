// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
use yncorkit_base::error::{Error, bail};
use yncorkit_shapes::{self as shapes, Cubic, Pen, Quad, Step};

pub use yncorkit_shapes::{Cap as LineCap, FillRule, Join as LineJoin, Transform};

use crate::{PathCurve, PathTiles, Pixels, Point, point, px};
use std::sync::Arc;

/// Style of the PathBuilder
pub enum PathStyle {
    /// Stroke style
    Stroke(StrokeOptions),
    /// Fill style
    Fill(FillOptions),
}

/// How to stroke a path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokeOptions {
    /// Width of the stroke.
    pub line_width: f32,
    /// Shape of the ends of open subpaths and dashes.
    pub line_cap: LineCap,
    /// Shape of corners.
    pub line_join: LineJoin,
    /// How long a miter join may get, as a multiple of the line width,
    /// before it is beveled instead.
    pub miter_limit: f32,
}

impl Default for StrokeOptions {
    fn default() -> Self {
        Self {
            line_width: 1.0,
            line_cap: LineCap::Butt,
            line_join: LineJoin::Miter,
            miter_limit: 4.0,
        }
    }
}

/// How to fill a path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FillOptions {
    /// How overlapping contours combine into the filled region.
    pub fill_rule: FillRule,
}

impl Default for FillOptions {
    fn default() -> Self {
        Self {
            fill_rule: FillRule::EvenOdd,
        }
    }
}

/// A [`Path`] builder.
pub struct PathBuilder {
    raw: shapes::Path,
    transform: Option<Transform>,
    /// PathStyle of the PathBuilder
    pub style: PathStyle,
    dash_array: Option<Vec<Pixels>>,
}

fn shape_point(p: Point<Pixels>) -> shapes::Point {
    shapes::at(p.x.0, p.y.0)
}

fn own_point(p: shapes::Point) -> Point<f32> {
    point(p.x, p.y)
}

/// How far, in logical pixels, the curves of an arc may be from it.
const ARC_TOLERANCE: f32 = 0.1;

impl Default for PathBuilder {
    fn default() -> Self {
        Self {
            raw: shapes::Path::default(),
            style: PathStyle::Fill(FillOptions::default()),
            transform: None,
            dash_array: None,
        }
    }
}

impl PathBuilder {
    /// Creates a new [`PathBuilder`] to build a Stroke path.
    pub fn stroke(width: Pixels) -> Self {
        Self {
            style: PathStyle::Stroke(StrokeOptions {
                line_width: width.0,
                ..Default::default()
            }),
            ..Self::default()
        }
    }

    /// Creates a new [`PathBuilder`] to build a Fill path.
    pub fn fill() -> Self {
        Self::default()
    }

    /// Sets the style of the [`PathBuilder`].
    pub fn with_style(self, style: PathStyle) -> Self {
        Self { style, ..self }
    }

    /// Sets the dash array of the [`PathBuilder`]. Fills ignore it.
    ///
    /// [MDN](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/stroke-dasharray)
    pub fn dash_array(mut self, dash_array: &[Pixels]) -> Self {
        // If an odd number of values is provided, then the list of values is repeated to yield an even number of values.
        // Thus, 5,3,2 is equivalent to 5,3,2,5,3,2.
        let array = if dash_array.len() % 2 == 1 {
            let mut new_dash_array = dash_array.to_vec();
            new_dash_array.extend_from_slice(dash_array);
            new_dash_array
        } else {
            dash_array.to_vec()
        };

        self.dash_array = Some(array);
        self
    }

    /// Move the current point to the given point.
    #[inline]
    pub fn move_to(&mut self, to: Point<Pixels>) {
        self.raw.move_to(shape_point(to));
    }

    /// Draw a straight line from the current point to the given point.
    #[inline]
    pub fn line_to(&mut self, to: Point<Pixels>) {
        self.raw.line_to(shape_point(to));
    }

    /// Draw a curve from the current point to the given point, using the given control point.
    #[inline]
    pub fn curve_to(&mut self, to: Point<Pixels>, ctrl: Point<Pixels>) {
        self.raw.quad_to(shape_point(ctrl), shape_point(to));
    }

    /// Adds a cubic Bézier to the [`Path`] given its two control points
    /// and its end point.
    #[inline]
    pub fn cubic_bezier_to(
        &mut self,
        to: Point<Pixels>,
        control_a: Point<Pixels>,
        control_b: Point<Pixels>,
    ) {
        self.raw
            .cubic_to(shape_point(control_a), shape_point(control_b), shape_point(to));
    }

    /// Adds an elliptical arc.
    pub fn arc_to(
        &mut self,
        radii: Point<Pixels>,
        x_rotation: Pixels,
        large_arc: bool,
        sweep: bool,
        to: Point<Pixels>,
    ) {
        self.raw.arc_to(
            shape_point(radii),
            x_rotation.0.to_radians(),
            (large_arc, sweep),
            shape_point(to),
            ARC_TOLERANCE,
        );
    }

    /// Equivalent to `arc_to` in relative coordinates.
    pub fn relative_arc_to(
        &mut self,
        radii: Point<Pixels>,
        x_rotation: Pixels,
        large_arc: bool,
        sweep: bool,
        to: Point<Pixels>,
    ) {
        let last = self.raw.last();
        let to = point(px(last.x) + to.x, px(last.y) + to.y);
        self.arc_to(radii, x_rotation, large_arc, sweep, to);
    }

    /// Adds a polygon.
    pub fn add_polygon(&mut self, points: &[Point<Pixels>], closed: bool) {
        for (index, place) in points.iter().enumerate() {
            if index == 0 {
                self.move_to(*place);
            } else {
                self.line_to(*place);
            }
        }
        if closed {
            self.close();
        }
    }

    /// Close the current sub-path.
    #[inline]
    pub fn close(&mut self) {
        self.raw.close();
    }

    /// Applies a transform to the path.
    #[inline]
    pub fn transform(&mut self, transform: Transform) {
        self.transform = Some(transform);
    }

    /// Applies a translation to the path.
    #[inline]
    pub fn translate(&mut self, to: Point<Pixels>) {
        self.then(Transform::translation(to.x.0, to.y.0));
    }

    /// Applies a scale to the path.
    #[inline]
    pub fn scale(&mut self, scale: f32) {
        self.then(Transform::scale(scale, scale));
    }

    /// Applies a rotation to the path.
    ///
    /// The `angle` is in degrees value in the range 0.0 to 360.0.
    #[inline]
    pub fn rotate(&mut self, angle: f32) {
        self.then(Transform::rotation(angle.to_radians()));
    }

    fn then(&mut self, next: Transform) {
        self.transform = Some(self.transform.unwrap_or_default().then(next));
    }

    /// Builds into a [`Path`].
    pub fn build(self) -> Result<Path, Error> {
        crate::fast::path_cache::build(self)
    }

    /// The transformed path, its style and dash array, for
    /// crate::fast::path_cache's key, and back.
    pub(crate) fn fast_into_parts(self) -> (shapes::Path, PathStyle, Option<Vec<Pixels>>) {
        let path = match self.transform {
            Some(transform) => self.raw.transformed(transform),
            None => self.raw,
        };
        (path, self.style, self.dash_array)
    }

    /// The curves a path shares with others of its shape (crate::fast::path_cache).
    pub(crate) fn fast_curves(path: &Path) -> &Arc<[PathCurve]> {
        &path.curves
    }

    /// The closed contours to fill, and the rule to fill them by.
    pub(crate) fn outline(
        path: &shapes::Path,
        style: PathStyle,
        dash_array: Option<&[Pixels]>,
    ) -> Result<(Vec<PathCurve>, FillRule), Error> {
        let options = match style {
            PathStyle::Stroke(options) => options,
            PathStyle::Fill(options) => return Ok((Self::contours(path)?, options.fill_rule)),
        };
        let pen = Pen {
            width: options.line_width,
            cap: options.line_cap,
            join: options.line_join,
            miter_limit: options.miter_limit,
        };
        let lengths = dash_array.map(|dashes| dashes.iter().map(|dash| dash.0).collect::<Vec<_>>());
        // An invalid dash array strokes undashed, as in SVG.
        let dashed = lengths.and_then(|lengths| shapes::dashed(path, &lengths));
        let outline = shapes::outline(dashed.as_ref().unwrap_or(path), &pen);
        Ok((Self::contours(&outline)?, FillRule::NonZero))
    }

    /// Every subpath of `path`, closed.
    fn contours(path: &shapes::Path) -> Result<Vec<PathCurve>, Error> {
        let mut output = Outline::default();
        for step in path.steps() {
            match *step {
                Step::Move(to) => output.move_to(own_point(to)),
                Step::Line(to) => output.line_to(own_point(to)),
                Step::Quad(over, to) => output.curve_to(own_point(to), own_point(over)),
                Step::Cubic(first, second, to) => {
                    output.cubic_to(own_point(to), own_point(first), own_point(second))
                }
                Step::Close => output.close(),
            }
        }
        output.into_curves()
    }
}

/// A filled path, ready to paint. Build one with [`PathBuilder`].
#[derive(Clone, Debug)]
pub struct Path {
    /// Closed contours of monotone curves, in logical pixels.
    curves: Arc<[PathCurve]>,
    even_odd: bool,
}

impl Path {
    pub(crate) fn from_curves(curves: Vec<PathCurve>, fill_rule: FillRule) -> Self {
        Self {
            curves: curves.into(),
            even_odd: matches!(fill_rule, FillRule::EvenOdd),
        }
    }

    pub(crate) fn even_odd(&self) -> bool {
        self.even_odd
    }

    /// Bin the curves into tiles in device pixels, for painting at the given
    /// display scale.
    pub(crate) fn bin(&self, scale: f32) -> PathTiles {
        crate::path_winding::bin(&self.curves, self.even_odd, scale)
    }
}

/// A path's contours as monotone curves, collected by [`PathBuilder`].
#[derive(Default)]
pub(crate) struct Outline {
    curves: Vec<PathCurve>,
    start: Point<f32>,
    current: Point<f32>,
    non_finite: bool,
}

impl Outline {
    /// Whether segments through these points can be added.
    fn accepts(&mut self, points: &[Point<f32>]) -> bool {
        self.non_finite |= !points
            .iter()
            .all(|point| point.x.is_finite() && point.y.is_finite());
        !self.non_finite
    }

    /// Close the current contour and start a new one at the given point.
    pub(crate) fn move_to(&mut self, to: Point<f32>) {
        if !self.accepts(&[to]) {
            return;
        }
        self.close();
        self.start = to;
        self.current = to;
    }

    pub(crate) fn line_to(&mut self, to: Point<f32>) {
        if self.accepts(&[to]) && to != self.current {
            self.curves.push(PathCurve::line(self.current, to));
            self.current = to;
        }
    }

    pub(crate) fn curve_to(&mut self, to: Point<f32>, ctrl: Point<f32>) {
        if !self.accepts(&[to, ctrl]) || (to == self.current && ctrl == self.current) {
            return;
        }
        PathCurve::push_monotone(&mut self.curves, self.current, ctrl, to);
        self.current = to;
    }

    pub(crate) fn cubic_to(&mut self, to: Point<f32>, ctrl1: Point<f32>, ctrl2: Point<f32>) {
        /// Maximum error, in logical pixels.
        const TOLERANCE: f32 = 0.25;
        if !self.accepts(&[to, ctrl1, ctrl2]) {
            return;
        }
        let at = |p: Point<f32>| shapes::at(p.x, p.y);
        let cubic = Cubic {
            from: at(self.current),
            first: at(ctrl1),
            second: at(ctrl2),
            to: at(to),
        };
        cubic.quads(TOLERANCE, |quad| self.curve_to(own_point(quad.to), own_point(quad.over)));
    }

    /// Close the current contour with a straight line back to its start.
    pub(crate) fn close(&mut self) {
        let start = self.start;
        self.line_to(start);
    }

    /// The curves, with every contour closed.
    pub(crate) fn into_curves(mut self) -> Result<Vec<PathCurve>, Error> {
        if self.non_finite {
            bail!("path has a non-finite point");
        }
        self.close();
        Ok(self.curves)
    }
}

impl PathCurve {
    fn new(p0: Point<f32>, ctrl: Point<f32>, p1: Point<f32>, sign: f32) -> Self {
        Self {
            p0,
            p1,
            a: point(p0.x - 2.0 * ctrl.x + p1.x, p0.y - 2.0 * ctrl.y + p1.y),
            b: point(2.0 * (ctrl.x - p0.x), 2.0 * (ctrl.y - p0.y)),
            sign,
            pad: 0,
        }
    }

    /// A line, with exactly zero quadratic terms.
    fn line(from: Point<f32>, to: Point<f32>) -> Self {
        let (p0, p1, sign) = downward(from, to);
        Self {
            p0,
            p1,
            a: point(0.0, 0.0),
            b: point(p1.x - p0.x, p1.y - p0.y),
            sign,
            pad: 0,
        }
    }

    /// Split a quadratic segment at its extrema into xy-monotone curves.
    fn push_monotone(curves: &mut Vec<Self>, p0: Point<f32>, ctrl: Point<f32>, p1: Point<f32>) {
        let at = |p: Point<f32>| shapes::at(p.x, p.y);
        let curve = Quad {
            from: at(p0),
            over: at(ctrl),
            to: at(p1),
        };
        curve.monotone(|monotone| {
            let from = own_point(monotone.from);
            let to = own_point(monotone.to);
            if from == to {
                return;
            }
            // Horizontal curves are kept: upward rays cross them.
            let (p0, p1, sign) = downward(from, to);
            curves.push(Self::new(p0, own_point(monotone.over), p1, sign));
        });
    }
}

fn downward(from: Point<f32>, to: Point<f32>) -> (Point<f32>, Point<f32>, f32) {
    if from.y > to.y {
        (to, from, -1.0)
    } else {
        (from, to, 1.0)
    }
}
