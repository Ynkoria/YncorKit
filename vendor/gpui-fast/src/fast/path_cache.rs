// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! Paths kept from one frame to the next.
//!
//! Upstream builds a path's outline (stroking it with tiny-skia) and bins its
//! curves into tiles every time it is painted, which for a sparkline in every
//! row of a table, a chart or a window-sized ground with holes is most of
//! what painting them costs, though most are the same shape as the frame
//! before.
//!
//! [`build`] keeps a built [`Path`] keyed by the builder's events and style,
//! so the same shape built again shares its curves; [`bin`] keeps the tiles
//! a path's curves were binned into at a scale, keyed by those shared curves,
//! so a path painted again unchanged is not binned again. Both give exactly
//! what building and binning again would.

use std::{cell::RefCell, hash::Hash, rc::Rc, sync::Arc};

use yncorkit_base::error::Error;
use gpui_util::collections::FxHashMap;
use yncorkit_shapes::Step;

use crate::{Path, PathBuilder, PathCurve, PathStyle, PathTiles};

/// How many shapes a generation keeps before the older one is let go.
const KEPT: usize = 2048;

/// How many bytes of curves and tiles a generation keeps before the older
/// one is let go. A thread keeps at most two generations.
const KEPT_BYTES: usize = 8 * 1024 * 1024;

/// Two generations of entries: those used since the last turn, and those
/// used before it. A hit in the older moves the entry to the newer; when the
/// newer outgrows the limits it becomes the older and the older is let go,
/// so an entry not used for a whole generation goes.
struct Generations<K, V> {
    newer: FxHashMap<K, (V, usize)>,
    older: FxHashMap<K, (V, usize)>,
    bytes: usize,
}

impl<K: Hash + Eq, V: Clone> Generations<K, V> {
    fn new() -> Self {
        Self {
            newer: FxHashMap::default(),
            older: FxHashMap::default(),
            bytes: 0,
        }
    }

    fn get(&mut self, key: &K) -> Option<V>
    where
        K: Clone,
    {
        if let Some((value, _)) = self.newer.get(key) {
            return Some(value.clone());
        }
        let (key, (value, bytes)) = self.older.remove_entry(key)?;
        self.insert(key, value.clone(), bytes);
        Some(value)
    }

    fn insert(&mut self, key: K, value: V, bytes: usize) {
        if self.newer.len() >= KEPT || self.bytes + bytes > KEPT_BYTES {
            self.older = std::mem::take(&mut self.newer);
            self.bytes = 0;
        }
        self.bytes += bytes;
        self.newer.insert(key, (value, bytes));
    }

}

/// A path's curves, compared by identity: [`build`] shares the curves of
/// every path of one shape, so the same shape has the same curves.
#[derive(Clone)]
struct CurvesKey(Arc<[PathCurve]>);

impl PartialEq for CurvesKey {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for CurvesKey {}

impl Hash for CurvesKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (Arc::as_ptr(&self.0) as *const PathCurve as usize).hash(state)
    }
}

thread_local! {
    static BUILT: RefCell<Generations<Rc<[u32]>, Path>> = RefCell::new(Generations::new());
    static BINNED: RefCell<Generations<(CurvesKey, bool, u32), Rc<PathTiles>>> =
        RefCell::new(Generations::new());
    static MOVED: RefCell<Generations<Rc<[u32]>, (Rc<PathTiles>, crate::Point<f32>)>> =
        RefCell::new(Generations::new());
}

/// Builds `builder` as [`PathBuilder::build`] does, sharing the curves of the
/// path last built of the same shape.
pub(crate) fn build(builder: PathBuilder) -> Result<Path, Error> {
    let (shape, style, dash_array) = builder.fast_into_parts();
    let key: Rc<[u32]> = shape_key(&shape, &style, dash_array.as_deref()).into();
    if let Some(path) = BUILT.with_borrow_mut(|built| built.get(&key)) {
        return Ok(path);
    }
    let (curves, fill_rule) = PathBuilder::outline(&shape, style, dash_array.as_deref())?;
    let path = Path::from_curves(curves, fill_rule);
    let bytes = key.len() * 4 + std::mem::size_of_val(&**PathBuilder::fast_curves(&path));
    BUILT.with_borrow_mut(|built| built.insert(key, path.clone(), bytes));
    Ok(path)
}

/// `path`'s curves binned into tiles at `scale`, as [`Path::bin`] gives
/// them, shared with the last time the same curves were binned at it.
pub(crate) fn bin(path: &Path, scale: f32) -> Rc<PathTiles> {
    let key = (
        CurvesKey(PathBuilder::fast_curves(&path).clone()),
        path.even_odd(),
        scale.to_bits(),
    );
    if let Some(tiles) = BINNED.with_borrow_mut(|binned| binned.get(&key)) {
        return tiles;
    }
    let tiles = match moved_key(&key.0.0, key.1, scale) {
        Some((moved, at)) => match MOVED.with_borrow_mut(|kept| kept.get(&moved)) {
            // The same shape at another whole device pixel: its tiles moved.
            Some((tiles, was)) => {
                Rc::new(tiles.translated(crate::point(at.x - was.x, at.y - was.y)))
            }
            None => {
                let tiles = Rc::new(path.bin(scale));
                let bytes = moved.len() * 4 + tiles_bytes(&tiles);
                MOVED.with_borrow_mut(|kept| kept.insert(moved, (tiles.clone(), at), bytes));
                tiles
            }
        },
        None => Rc::new(path.bin(scale)),
    };
    let bytes = tiles_bytes(&tiles);
    BINNED.with_borrow_mut(|binned| binned.insert(key, tiles.clone(), bytes));
    tiles
}

fn tiles_bytes(tiles: &PathTiles) -> usize {
    std::mem::size_of_val(tiles.tiles()) + std::mem::size_of_val(tiles.curves())
}

/// The key a path's curves are kept by wherever they lie, with the whole
/// device pixel their first point lies in: the curves relative to that
/// point, the point's offset within its pixel, the fill rule and the scale.
/// Paths of one key bin into tiles that differ only by the move between
/// their pixels, as a scrolled sparkline or chart does every frame.
fn moved_key(
    curves: &[PathCurve],
    even_odd: bool,
    scale: f32,
) -> Option<(Rc<[u32]>, crate::Point<f32>)> {
    let first = curves.first()?.p0;
    let device = crate::point(first.x * scale, first.y * scale);
    let at = crate::point(device.x.floor(), device.y.floor());
    // Far from the origin a move is no longer exact in f32.
    if !(at.x.abs() < 65536. && at.y.abs() < 65536.) {
        return None;
    }
    // On the 1/256 grid the binner snaps end points to.
    let within = |v: f32| ((v * 256.).round() as i32) as u32;
    let mut key = Vec::with_capacity(curves.len() * 9 + 4);
    key.extend([
        within(device.x - at.x),
        within(device.y - at.y),
        even_odd as u32,
        scale.to_bits(),
    ]);
    for curve in curves {
        key.extend([
            (curve.p0.x - first.x).to_bits(),
            (curve.p0.y - first.y).to_bits(),
            (curve.p1.x - first.x).to_bits(),
            (curve.p1.y - first.y).to_bits(),
            curve.a.x.to_bits(),
            curve.a.y.to_bits(),
            curve.b.x.to_bits(),
            curve.b.y.to_bits(),
            curve.sign.to_bits(),
        ]);
    }
    Some((key.into(), at))
}

/// `tiles` without those lying entirely outside `mask`, shared when none do.
pub(crate) fn visible(
    tiles: Rc<PathTiles>,
    mask: crate::Bounds<crate::ScaledPixels>,
) -> Rc<PathTiles> {
    let visible = |tile: &crate::PathTile| {
        tile.top_left.x < mask.right().0
            && tile.top_left.y < mask.bottom().0
            && tile.bottom_right.x > mask.origin.x.0
            && tile.bottom_right.y > mask.origin.y.0
    };
    if tiles.tiles().iter().all(visible) {
        return tiles;
    }
    // A copy: moving by nothing keeps every coordinate.
    let mut tiles = tiles.translated(crate::point(0., 0.));
    tiles.retain_visible(mask);
    Rc::new(tiles)
}

/// The key a shape is kept by: its transformed events and how it is stroked
/// or filled, as bits, so that only the same shape matches.
fn shape_key(
    path: &yncorkit_shapes::Path,
    style: &PathStyle,
    dash_array: Option<&[crate::Pixels]>,
) -> Vec<u32> {
    let mut key = Vec::with_capacity(64);
    let point = |key: &mut Vec<u32>, point: yncorkit_shapes::Point| {
        key.push(point.x.to_bits());
        key.push(point.y.to_bits());
    };
    for step in path.steps() {
        let (kind, points): (u32, &[_]) = match step {
            Step::Move(to) => (0, &[*to]),
            Step::Line(to) => (1, &[*to]),
            Step::Quad(over, to) => (2, &[*over, *to]),
            Step::Cubic(first, second, to) => (3, &[*first, *second, *to]),
            Step::Close => (4, &[]),
        };
        key.push(kind);
        points.iter().for_each(|place| point(&mut key, *place));
    }
    key.push(u32::MAX);
    match style {
        PathStyle::Stroke(options) => {
            key.push(0);
            key.push(options.line_width.to_bits());
            key.push(options.line_cap as u32);
            key.push(options.line_join as u32);
            key.push(options.miter_limit.to_bits());
        }
        PathStyle::Fill(options) => {
            key.push(1);
            key.push(options.fill_rule as u32);
        }
    }
    if let Some(dash_array) = dash_array {
        key.push(u32::MAX - 2);
        key.extend(dash_array.iter().map(|dash| dash.0.to_bits()));
    }
    key
}

