// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
use crate::{Overflow, PathHash, Pixels, Point, ScrollDelta, Size, Window, point, px};

impl ScrollDelta {
    /// Converts this scroll delta into pixels for the target scroll viewport.
    /// Horizontal pages scale with the viewport width, and vertical pages with its height.
    pub fn pixel_delta_for_viewport(
        &self,
        line_height: Pixels,
        viewport: Size<Pixels>,
    ) -> Point<Pixels> {
        match self {
            Self::Pages(delta) => point(viewport.width * delta.x, viewport.height * delta.y),
            _ => self.pixel_delta(line_height),
        }
    }
}

pub(crate) fn is_precise(delta: ScrollDelta) -> bool {
    matches!(delta, ScrollDelta::Pixels(_))
}

pub(crate) fn pixel_step(delta: Point<f32>, line_height: Pixels) -> Point<Pixels> {
    point(line_height * delta.x, line_height * delta.y)
}

pub(crate) fn coalesce_steps(a: Point<f32>, b: Point<f32>) -> Point<f32> {
    let coalesce_axis = |a: f32, b: f32| if a.signum() == b.signum() { a + b } else { b };
    point(coalesce_axis(a.x, b.x), coalesce_axis(a.y, b.y))
}

pub(crate) fn div_delta(
    delta: ScrollDelta,
    line_height: Pixels,
    mut viewport: Size<Pixels>,
    overflow: Point<Overflow>,
    restrict_scroll_to_axis: bool,
) -> Point<Pixels> {
    if !restrict_scroll_to_axis && matches!(delta, ScrollDelta::Pages(_)) {
        // A wheel step redirected to the only scrollable axis uses that axis's page size.
        match (overflow.x, overflow.y) {
            (Overflow::Scroll, y) if y != Overflow::Scroll => viewport.height = viewport.width,
            (x, Overflow::Scroll) if x != Overflow::Scroll => viewport.width = viewport.height,
            _ => {}
        }
    }
    delta.pixel_delta_for_viewport(line_height, viewport)
}

pub(crate) fn div_offset(
    offset: Point<Pixels>,
    delta: ScrollDelta,
    pixels: Point<Pixels>,
    max: Point<Pixels>,
) -> Point<Pixels> {
    if matches!(delta, ScrollDelta::Pages(_)) {
        // Clamp page steps before repaint so an immediate reversal starts from the edge.
        let step = |offset: Pixels, delta: Pixels, max: Pixels| {
            if delta == Pixels::ZERO {
                offset
            } else {
                (offset.clamp(-max, Pixels::ZERO) + delta).clamp(-max, Pixels::ZERO)
            }
        };
        point(
            step(offset.x, pixels.x, max.x),
            step(offset.y, pixels.y, max.y),
        )
    } else {
        offset + pixels
    }
}

#[derive(Default)]
pub(crate) struct ListWheelScroll {
    delta: ScrollDelta,
    base: Option<Pixels>,
    top: Option<Pixels>,
    placement: Option<PathHash>,
}

impl ListWheelScroll {
    pub(crate) fn new(window: &Window) -> Self {
        Self {
            placement: crate::fast::layers::lists::wheel_placement(window),
            ..Self::default()
        }
    }

    pub(crate) fn placement(&self) -> Option<PathHash> {
        self.placement
    }

    pub(crate) fn accumulate(&mut self, delta: ScrollDelta) {
        if matches!(delta, ScrollDelta::Pages(_)) || matches!(self.delta, ScrollDelta::Pages(_)) {
            // Page steps start from the actual, clamped offset. When another
            // input unit takes over, coalesce that run from the same offset.
            self.base = self.top;
            self.delta = delta;
        } else {
            self.delta = self.delta.coalesce(delta);
        }
    }

    pub(crate) fn pixel_delta(&self, viewport: Size<Pixels>) -> Pixels {
        self.delta.pixel_delta_for_viewport(px(20.), viewport).y
    }

    pub(crate) fn scroll_top(
        &mut self,
        delta_y: Pixels,
        scroll_max: Pixels,
        initial_top: impl FnOnce() -> Pixels,
    ) -> Pixels {
        let base = self.base.unwrap_or_else(initial_top);
        let top = (base - delta_y).clamp(Pixels::ZERO, scroll_max);
        self.top = Some(top);
        top
    }
}

pub(crate) fn inspector_depth_delta(delta: ScrollDelta) -> f32 {
    // This should be kept in sync with SCROLL_LINES in x11 platform.
    const SCROLL_LINES: f32 = 3.0;
    const SCROLL_PIXELS_PER_LAYER: f32 = 36.0;
    match delta {
        ScrollDelta::Pages(pages) => pages.y,
        delta => {
            f32::from(
                delta
                    .pixel_delta(px(SCROLL_PIXELS_PER_LAYER / SCROLL_LINES))
                    .y,
            ) / SCROLL_PIXELS_PER_LAYER
        }
    }
}

