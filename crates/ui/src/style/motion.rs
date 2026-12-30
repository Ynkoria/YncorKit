use gpui::prelude::*;
use gpui::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::panic::Location;
use std::time::{Duration, Instant};
use super::{PageMotion, motion_time, page_motion};

const ARRIVING: Duration = Duration::from_millis(190);
const GLIDING: Duration = Duration::from_millis(200);
const SPRINGING: Duration = Duration::from_millis(300);
const FIRST_SEEN: f32 = 0.3;
const PAGE_WAY: f32 = 16.;
const OVERSHOOT: f32 = 1.9;

thread_local! {
    static MOVED: Cell<Point<Pixels>> = const { Cell::new(Point::new(px(0.), px(0.))) };
    static PLACES: RefCell<HashMap<&'static str, Place>> = RefCell::new(HashMap::new());
}

pub fn arrive<E>(id: impl Into<ElementId>, from: [f32; 2], content: E) -> Arriving<E>
where
    E: IntoElement + Styled + 'static,
{
    let from = point(px(from[0]), px(from[1]));
    Arriving { id: id.into(), turn: 0, from, motion: PageMotion::Slide, content: Some(content) }
}

pub fn arrive_page(id: impl Into<ElementId>, turn: usize, is_below: bool, page: Div) -> Arriving<Div> {
    let motion = page_motion();
    let way = if is_below { PAGE_WAY } else { -PAGE_WAY };
    let from = match motion {
        PageMotion::Slide => [0., way],
        PageMotion::Side => [2. * way, 0.],
        PageMotion::Spring => [0., 1.8 * way],
        PageMotion::Reveal | PageMotion::Fade => [0., 0.],
    };
    Arriving { turn, motion, ..arrive(id, from, page) }
}

pub fn glide(group: &'static str, place: impl Into<ElementId>, content: Div) -> Gliding {
    let content = content.size_full().into_any_element();
    Gliding { group: Some(group), place: place.into(), content, edge: px(-1.) }
}

pub fn glide_alone(place: impl Into<ElementId>, content: Div) -> Gliding {
    let content = content.size_full().into_any_element();
    Gliding { group: None, place: place.into(), content, edge: px(0.) }
}

fn progress(started: Instant, total: Duration) -> f32 {
    let (passed, total) = (started.elapsed().as_secs_f32(), motion_time(total).as_secs_f32());
    if passed >= total { 1. } else { ease(passed / total) }
}

fn ease(passed: f32) -> f32 {
    1. - (1. - passed).powi(3)
}

fn spring(progress: f32) -> f32 {
    let left = 1. - progress;
    1. + left * left * (OVERSHOOT * progress - left)
}

pub struct Arriving<E> {
    id: ElementId,
    turn: usize,
    from: Point<Pixels>,
    motion: PageMotion,
    content: Option<E>,
}

impl<E: IntoElement + Styled + 'static> Element for Arriving<E> {
    type RequestLayoutState = (AnyElement, f32);
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let started = window.with_optional_element_state(id, |known: Option<Option<(usize, Instant)>>, _| {
            let known = known.flatten().filter(|(turn, _)| *turn == self.turn);
            let started = known.map_or_else(Instant::now, |(_, started)| started);
            (started, id.map(|_| (self.turn, started)))
        });
        let total = if self.motion == PageMotion::Spring { SPRINGING } else { ARRIVING };
        let progress = progress(started, total);
        let mut content = match self.content.take() {
            Some(content) if progress < 1. => {
                window.request_animation_frame();
                content.opacity(FIRST_SEEN + (1. - FIRST_SEEN) * progress).into_any_element()
            }
            Some(content) => content.into_any_element(),
            None => Empty.into_any_element(),
        };
        let layout = content.request_layout(window, cx);
        (layout, (content, progress))
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (content, progress): &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let place = match self.motion {
            PageMotion::Spring => spring(*progress),
            _ => *progress,
        };
        let (moved, before) = (self.from * (1. - place), MOVED.get());
        MOVED.set(before + moved);
        window.with_element_offset(moved, |window| {
            content.prepaint(window, cx);
        });
        MOVED.set(before);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (content, progress): &mut Self::RequestLayoutState,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let mask = (self.motion == PageMotion::Reveal && *progress < 1.).then(|| {
            let hidden = bounds.size.height * (0.5 * (1. - *progress));
            let origin = point(bounds.origin.x, bounds.origin.y + hidden);
            let shown = size(bounds.size.width, bounds.size.height - hidden * 2.);
            ContentMask { bounds: Bounds { origin, size: shown } }
        });
        window.with_content_mask(mask, |window| content.paint(window, cx));
    }
}

#[derive(Clone, Debug)]
struct Place {
    name: ElementId,
    shown: Bounds<Pixels>,
    from: Bounds<Pixels>,
    started: Option<Instant>,
}

impl Place {
    fn new(name: ElementId, bounds: Bounds<Pixels>) -> Self {
        Self { name, shown: bounds, from: bounds, started: None }
    }

    fn follow(mut self, name: &ElementId, bounds: Bounds<Pixels>) -> Self {
        if self.name != *name {
            self.name = name.clone();
            self.from = self.shown;
            self.started = Some(Instant::now());
        }
        let progress = self.started.map_or(1., |started| progress(started, GLIDING));
        self.started = self.started.filter(|_| progress < 1.);
        self.shown = between(self.from, bounds, progress);
        self
    }
}

fn between(from: Bounds<Pixels>, to: Bounds<Pixels>, progress: f32) -> Bounds<Pixels> {
    let part = |from: Pixels, to: Pixels| if progress < 1. { from + (to - from) * progress } else { to };
    Bounds {
        origin: point(part(from.origin.x, to.origin.x), part(from.origin.y, to.origin.y)),
        size: size(part(from.size.width, to.size.width), part(from.size.height, to.size.height)),
    }
}

pub struct Gliding {
    group: Option<&'static str>,
    place: ElementId,
    content: AnyElement,
    edge: Pixels,
}

impl Element for Gliding {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        self.group.is_none().then(|| "gliding".into())
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let style = Style {
            position: Position::Absolute,
            inset: Edges::all(self.edge.into()),
            ..Style::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let name = &self.place;
        let moved = MOVED.get();
        let bounds = Bounds { origin: bounds.origin - moved, ..bounds };
        let follow = |known: Option<Place>| {
            known.unwrap_or_else(|| Place::new(name.clone(), bounds)).follow(name, bounds)
        };
        let place = match self.group {
            Some(group) => PLACES.with_borrow_mut(|places| {
                let place = follow(places.remove(group));
                places.insert(group, place.clone());
                place
            }),
            None => window.with_optional_element_state(id, |known: Option<Option<Place>>, _| {
                let place = follow(known.flatten());
                (place.clone(), id.map(|_| place))
            }),
        };
        if place.started.is_some() {
            window.request_animation_frame();
        }
        let space = place.shown.size.map(AvailableSpace::Definite);
        self.content.prepaint_as_root(place.shown.origin + moved, space, window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.content.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::{Place, between, spring};
    use gpui::{Bounds, Pixels, bounds, point, px, size};
    use std::time::{Duration, Instant};

    fn at(top: f32) -> Bounds<Pixels> {
        bounds(point(px(0.), px(top)), size(px(10.), px(10.)))
    }

    #[test]
    fn a_mark_starts_where_it_is_seen_and_ends_in_its_place() {
        assert_eq!(between(at(0.), at(100.), 0.), at(0.));
        assert_eq!(between(at(0.), at(100.), 0.5), at(50.));
        assert_eq!(between(at(0.), at(100.), 1.), at(100.));
    }

    #[test]
    fn a_mark_moves_only_when_another_place_is_chosen() {
        let first = Place::new("first".into(), at(0.));
        let scrolled = first.follow(&"first".into(), at(-40.));
        assert_eq!((scrolled.shown, scrolled.started), (at(-40.), None));
        let mut turned = scrolled.follow(&"second".into(), at(60.));
        assert_eq!(turned.from, at(-40.));
        turned.started = Instant::now().checked_sub(Duration::from_secs(1));
        let ended = turned.follow(&"second".into(), at(60.));
        assert_eq!((ended.shown, ended.started), (at(60.), None));
    }

    #[test]
    fn a_spring_passes_its_place_and_comes_back() {
        assert_eq!((spring(0.), spring(1.)), (0., 1.));
        assert!((1..20).any(|step| spring(step as f32 / 20.) > 1.03));
    }
}
