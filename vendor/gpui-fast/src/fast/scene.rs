// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! Putting a finished scene in drawing order without moving its primitives
//! more than once or allocating, and scene helpers for tests: a finished scene
//! described as text, to compare two frames by, and forgetting the orderings
//! the bounds tree replays.

use crate::{
    DrawOrder, MonochromeSprite, PaintSurface, PaintedPath, PolychromeSprite, Quad, Scene, Shadow,
    SubpixelSprite, Underline,
};
use std::mem;

#[derive(Default, PartialEq)]
pub(crate) enum ScenePurpose {
    #[default]
    Draw,
    RowRecording,
}

/// Room to sort a scene's primitives in, kept from one frame to the next so
/// that a frame does not allocate megabytes to put what it drew in order.
#[derive(Default)]
pub(crate) struct SortScratch {
    permutation: Permutation,
    shadows: Vec<Shadow>,
    quads: Vec<Quad>,
    paths: Vec<PaintedPath>,
    underlines: Vec<Underline>,
    monochrome_sprites: Vec<MonochromeSprite>,
    subpixel_sprites: Vec<SubpixelSprite>,
    polychrome_sprites: Vec<PolychromeSprite>,
    surfaces: Vec<PaintSurface>,
}

/// The order to gather a kind of primitive in, and what working it out takes.
#[derive(Default)]
struct Permutation {
    /// The index of the primitive to put at each place.
    order: Vec<u32>,
    /// For each draw order, how many primitives have it, and then where the
    /// next of them goes.
    counts: Vec<u32>,
    /// Draw orders packed with indices, when they are too spread out to count.
    keys: Vec<u64>,
    /// Sprites' draw orders, textures and tiles packed with indices.
    wide_keys: Vec<u128>,
}

/// How much wider than the number of primitives their draw orders may spread
/// before [`sort_by_draw_order`] sorts them rather than counting them, so that
/// the counts are never much longer than the primitives.
const MAX_ORDERS_PER_PRIMITIVE: usize = 4;

/// Puts `items` in draw order, keeping the order they came in among those of
/// one draw order, as a stable sort does.
///
/// A primitive's draw order is one past the greatest among the primitives
/// before it that it overlaps, or its layer's, so a scene of thousands of
/// primitives has a few dozen of them. They are counted rather than compared:
/// one pass counts how many primitives have each order, the next puts each
/// where its order's run is up to. Orders spread wider than
/// [`MAX_ORDERS_PER_PRIMITIVE`] allows are sorted as packed keys instead. A
/// scene with no primitive out of order is left as it is.
fn sort_by_draw_order<T: Clone>(
    items: &mut Vec<T>,
    permutation: &mut Permutation,
    gathered: &mut Vec<T>,
    draw_order: impl Fn(&T) -> DrawOrder,
) {
    if items.len() < 2 {
        return;
    }
    let mut max = 0;
    let mut sorted = true;
    let mut previous = 0;
    for item in items.iter() {
        let order = draw_order(item);
        sorted &= order >= previous;
        previous = order;
        max = max.max(order);
    }
    if sorted {
        return;
    }
    let Permutation {
        order,
        counts,
        keys,
        ..
    } = permutation;
    if max as usize > items.len() * MAX_ORDERS_PER_PRIMITIVE {
        keys.clear();
        keys.extend(
            items
                .iter()
                .enumerate()
                .map(|(index, item)| (u64::from(draw_order(item)) << 32) | index as u64),
        );
        keys.sort_unstable();
        order.clear();
        order.extend(keys.iter().map(|&key| key as u32));
    } else {
        counts.clear();
        counts.resize(max as usize + 1, 0);
        for item in items.iter() {
            counts[draw_order(item) as usize] += 1;
        }
        let mut start = 0;
        for count in counts.iter_mut() {
            let primitives = *count;
            *count = start;
            start += primitives;
        }
        order.clear();
        order.resize(items.len(), 0);
        for (index, item) in items.iter().enumerate() {
            let next = &mut counts[draw_order(item) as usize];
            order[*next as usize] = index as u32;
            *next += 1;
        }
    }
    gather(items, order.iter().copied(), gathered);
}

struct SpriteRange {
    min_order: u64,
    min_tile: u64,
    width: u64,
    size: usize,
}

#[inline]
fn pack_sprite_keys<T>(
    items: &[T],
    keys: &mut Vec<u64>,
    key: &impl Fn(&T) -> (DrawOrder, u32, u32),
) -> Option<SpriteRange> {
    keys.clear();
    keys.reserve(items.len());
    let (_, first_texture, first_tile) = key(&items[0]);
    let mut texture_id_differences = 0;
    let mut texture_tile_offset_differences = 0;
    let mut min_tile = u32::MAX;
    let mut max_tile = 0;
    let mut min_order = u32::MAX;
    let mut max_order = 0;
    for (index, item) in items.iter().enumerate() {
        let (draw_order, texture, tile) = key(item);
        if draw_order >= 1 << 8 || texture >= 1 << 16 || tile >= 1 << 24 {
            return None;
        }
        texture_id_differences |= texture ^ first_texture;
        texture_tile_offset_differences |= (texture + first_tile) ^ (tile + first_texture);
        min_tile = min_tile.min(tile);
        max_tile = max_tile.max(tile);
        min_order = min_order.min(draw_order);
        max_order = max_order.max(draw_order);
        keys.push(
            (u64::from(draw_order) << 56)
                | (u64::from(texture) << 40)
                | (u64::from(tile) << 16)
                | index as u64,
        );
    }
    let width = u64::from(max_tile - min_tile + 1);
    let size = u64::from(max_order - min_order + 1) * width;
    let tile_order_preserves_texture_order =
        texture_id_differences == 0 || texture_tile_offset_differences == 0;
    if keys.len() < 1024 || !tile_order_preserves_texture_order || size > 8192 {
        return None;
    }
    Some(SpriteRange {
        min_order: u64::from(min_order),
        min_tile: u64::from(min_tile),
        width,
        size: size as usize,
    })
}

fn sprite_order(keys: &[u64], range: SpriteRange, counts: &mut Vec<u32>, order: &mut Vec<u32>) {
    let rank = |k: u64| {
        (((k >> 56) - range.min_order) * range.width + ((k >> 16) & 0xff_ffff) - range.min_tile)
            as usize
    };
    counts.clear();
    counts.resize(range.size, 0);
    for &k in keys {
        counts[rank(k)] += 1;
    }
    let mut start = 0;
    for n in counts.iter_mut() {
        let next = start + *n;
        *n = start;
        start = next;
    }
    order.resize(keys.len(), 0);
    for &k in keys {
        let n = &mut counts[rank(k)];
        order[*n as usize] = k as u16 as u32;
        *n += 1;
    }
}

/// Puts sprites in draw order, those of one draw order grouped by the atlas
/// texture they come from and then by tile, keeping the order they came in
/// among sprites of one tile, as a stable sort does.
///
/// The draw order, texture, tile and index of each sprite are packed into one
/// integer, so the sort compares integers lying next to each other rather
/// than reaching into a sprite for its key on every comparison. Sprites
/// already in that order are left as they are.
#[inline(never)]
fn sort_sprites<T: Clone>(
    items: &mut Vec<T>,
    permutation: &mut Permutation,
    gathered: &mut Vec<T>,
    key: impl Fn(&T) -> (DrawOrder, u32, u32),
) {
    if items.len() < 2 {
        return;
    }
    let Permutation {
        keys,
        wide_keys,
        counts,
        order,
    } = permutation;
    if items.len() <= usize::from(u16::MAX) + 1 {
        let range = pack_sprite_keys(items, keys, &key);
        if keys.len() == items.len() {
            if !keys.is_sorted() {
                if let Some(range) = range {
                    sprite_order(keys, range, counts, order);
                    gather(items, order.iter().copied(), gathered);
                    return;
                }
                keys.sort_unstable();
                gather(
                    items,
                    keys.iter().map(|&key| u32::from(key as u16)),
                    gathered,
                );
            }
            return;
        }
    }
    wide_keys.clear();
    wide_keys.extend(items.iter().enumerate().map(|(index, item)| {
        let (draw_order, texture, tile) = key(item);
        (u128::from(draw_order) << 96)
            | (u128::from(texture) << 64)
            | (u128::from(tile) << 32)
            | index as u128
    }));
    if wide_keys.is_sorted() {
        return;
    }
    wide_keys.sort_unstable();
    gather(items, wide_keys.iter().map(|&key| key as u32), gathered);
}

/// Puts the item at `order[i]` at place `i`.
///
/// Sorting indices and then gathering once moves each item a single time,
/// where sorting the items themselves moves them as often as the sort needs
/// to compare them — and these items are 112 to 168 bytes each.
fn gather<T: Clone>(items: &mut Vec<T>, order: impl Iterator<Item = u32>, gathered: &mut Vec<T>) {
    gathered.clear();
    gathered.extend(order.map(|index| items[index as usize].clone()));
    mem::swap(items, gathered);
}

impl Scene {

}

/// What [`Scene::finish`] does: puts every primitive in drawing order.
/// Sprites of one order are grouped by the atlas texture they come from:
/// a batch draws from one texture, and tile ids, which each texture
/// numbers from zero, would interleave them.
#[inline]
pub(crate) fn sort_in_drawing_order(scene: &mut Scene) {
    crate::fast::rounded_clip_scene::compile(scene);
    let scratch = &mut scene.sort_scratch;
    macro_rules! sort {
        ($field:ident, $order:expr) => {
            sort_by_draw_order(
                &mut scene.$field,
                &mut scratch.permutation,
                &mut scratch.$field,
                $order,
            )
        };
    }
    macro_rules! sort_sprites {
        ($field:ident) => {
            sort_sprites(
                &mut scene.$field,
                &mut scratch.permutation,
                &mut scratch.$field,
                |sprite| {
                    (
                        sprite.order,
                        sprite.tile.texture_id.index,
                        sprite.tile.tile_id.0,
                    )
                },
            )
        };
    }
    sort!(shadows, |shadow: &Shadow| shadow.order);
    sort!(quads, |quad: &Quad| quad.order);
    sort!(paths, |path: &PaintedPath| path.order);
    sort!(underlines, |underline: &Underline| underline.order);
    sort_sprites!(monochrome_sprites);
    sort_sprites!(subpixel_sprites);
    sort_sprites!(polychrome_sprites);
    sort!(surfaces, |surface: &PaintSurface| surface.order);
}

/// What a platform's partial redraw compares a painted path by: its draw
/// order and a key that changes when the pixels it paints may change (its
/// binned tiles, shared while the path keeps its shape and place, and its
/// paint).
pub fn painted_path_key(path: &PaintedPath) -> (DrawOrder, u64) {
    use std::hash::{Hash as _, Hasher as _};
    let mut hasher = gpui_util::collections::FxHasher::default();
    (std::rc::Rc::as_ptr(&path.tiles) as usize).hash(&mut hasher);
    for value in [
        path.bounds.origin.x.0,
        path.bounds.origin.y.0,
        path.bounds.size.width.0,
        path.bounds.size.height.0,
    ] {
        value.to_bits().hash(&mut hasher);
    }
    format!("{:?}", path.paint.color).hash(&mut hasher);
    (path.paint.even_odd == true.into()).hash(&mut hasher);
    (path.order, hasher.finish())
}

/// Sets the draw order of `primitive`, as the scene keeps it in its paint
/// operations: upstream assigns orders only to the primitives it batches,
/// while `fast::layers` reads them from the paint operations (baking a
/// layer's background, ordering its tiles).
pub(crate) fn set_draw_order(primitive: &mut crate::scene::Primitive, order: DrawOrder) {
    use crate::scene::Primitive;
    match primitive {
        Primitive::Shadow(p) => p.order = order,
        Primitive::Quad(p) => p.order = order,
        Primitive::Path(p) => p.order = order,
        Primitive::Underline(p) => p.order = order,
        Primitive::MonochromeSprite(p) => p.order = order,
        Primitive::SubpixelSprite(p) => p.order = order,
        Primitive::PolychromeSprite(p) => p.order = order,
        Primitive::Surface(p) => p.order = order,
        Primitive::NativeView(p) => p.order = order,
    }
}

/// Starts collecting the pieces upstream's `Window::insert_quad` splits a
/// quad into, to insert them together at [`end_quad_pieces`].
pub(crate) fn begin_quad_pieces(scene: &mut Scene) {
    scene.fast_quad_pieces = Some(smallvec::SmallVec::new());
}

pub(crate) fn end_quad_pieces(scene: &mut Scene) {
    if let Some(pieces) = scene.fast_quad_pieces.take() {
        insert_quad_pieces(scene, &pieces);
    }
}

/// Keeps `primitive` as a piece while pieces are collected, or hands it back.
pub(crate) fn quad_piece(
    scene: &mut Scene,
    primitive: crate::scene::Primitive,
) -> Option<crate::scene::Primitive> {
    match (&mut scene.fast_quad_pieces, primitive) {
        (Some(pieces), crate::scene::Primitive::Quad(quad)) => {
            pieces.push(quad);
            None
        }
        (_, primitive) => Some(primitive),
    }
}

/// Inserts the pieces a quad was split into (upstream's `Window::insert_quad`
/// splits a bordered or rounded quad into its interior and four strips).
///
/// The pieces don't overlap, so they can share one place in the drawing
/// order: the one the quad as a whole would get. That is one insert into the
/// bounds tree instead of five, and the same insert from one frame to the
/// next, which the tree replays. Inside a layer the pieces already share the
/// layer's place, so they are inserted as they are.
pub(crate) fn insert_quad_pieces(scene: &mut Scene, pieces: &[Quad]) {
    if pieces.len() < 2 || !scene.fast_top_level() {
        for piece in pieces {
            scene.insert_primitive(*piece);
        }
        return;
    }
    let pieces: smallvec::SmallVec<[_; 5]> = pieces
        .iter()
        .map(|piece| (*piece, quad_clipped_bounds(piece)))
        .collect();
    insert_bounded_pieces(scene, &pieces);
}

/// A quad's bounds clipped to its content mask (quads have no transformation),
/// without building a `Primitive` around it.
#[inline]
fn quad_clipped_bounds(quad: &Quad) -> crate::Bounds<crate::ScaledPixels> {
    quad.bounds.intersect(&quad.content_mask.bounds)
}

/// [`insert_quad_pieces`] with each piece's clipped bounds worked out once.
fn insert_bounded_pieces(scene: &mut Scene, pieces: &[(Quad, crate::Bounds<crate::ScaledPixels>)]) {
    if scene.fast_purpose == ScenePurpose::RowRecording || !scene.fast_top_level() {
        for (piece, _) in pieces {
            scene.insert_primitive(*piece);
        }
        return;
    }
    if let [(piece, bounds)] = pieces {
        if !bounds.is_empty() {
            let index = scene.paint_operations.len();
            let order = crate::fast::beyond_window::bands::order(scene, *bounds, index);
            scene.fast_push_quad(*piece, order);
        }
        return;
    }
    let mut union = None::<crate::Bounds<crate::ScaledPixels>>;
    for (_, bounds) in pieces {
        if !bounds.is_empty() {
            union = Some(match union {
                Some(union) => union.join(bounds),
                None => *bounds,
            });
        }
    }
    let Some(union) = union else {
        return;
    };
    let index = scene.paint_operations.len();
    let order = crate::fast::beyond_window::bands::order(scene, union, index);
    for (piece, bounds) in pieces {
        if bounds.is_empty() {
            continue;
        }
        scene.fast_push_quad(*piece, order);
    }
}

/// Consecutive quads being replayed that can be inserted as the pieces of
/// one, see [`insert_quad_pieces`]: they have the same bounds (a split quad's
/// pieces keep the bounds of the whole) and don't overlap.
#[derive(Default)]
pub(crate) struct QuadRun {
    pieces: smallvec::SmallVec<[(Quad, crate::Bounds<crate::ScaledPixels>); 5]>,
}

impl QuadRun {
    pub(crate) fn push(&mut self, scene: &mut Scene, quad: Quad) {
        let bounds = quad_clipped_bounds(&quad);
        if let Some((first, _)) = self.pieces.first()
            && (first.bounds != quad.bounds
                || self
                    .pieces
                    .iter()
                    .any(|(_, piece)| piece.intersects(&bounds)))
        {
            self.flush(scene);
        }
        self.pieces.push((quad, bounds));
    }

    pub(crate) fn flush(&mut self, scene: &mut Scene) {
        if !self.pieces.is_empty() {
            insert_bounded_pieces(scene, &self.pieces);
            self.pieces.clear();
        }
    }
}

/// Replays a top-level layer of the previous scene (`operations` starts at its
/// `StartLayer`) the way painting it would insert it: one place in the drawing
/// order for the union of what it painted, in one pass instead of collecting
/// it as a pending layer. Gives up (`None`) on nested layers, rounded clips and
/// native views, which the general path handles; otherwise returns how many
/// operations it replayed.
pub(crate) fn replay_flat_layer(
    scene: &mut Scene,
    operations: &[crate::scene::PaintOperation],
) -> Option<usize> {
    use crate::scene::{PaintOperation, Primitive};
    if scene.fast_purpose == ScenePurpose::RowRecording {
        return None;
    }
    let PaintOperation::StartLayer(layer_bounds) = operations.first()? else {
        return None;
    };
    let mut union = None::<crate::Bounds<crate::ScaledPixels>>;
    let mut end = None;
    // What painting clipped away, which is rare.
    let mut clipped_away = smallvec::SmallVec::<[usize; 4]>::new();
    for (index, operation) in operations.iter().enumerate().skip(1) {
        match operation {
            PaintOperation::Primitive(Primitive::NativeView(_)) => return None,
            PaintOperation::Primitive(primitive) => {
                let bounds = primitive.clipped_bounds();
                if bounds.is_empty() {
                    clipped_away.push(index);
                } else {
                    union = Some(match union {
                        Some(union) => union.union(&bounds),
                        None => bounds,
                    });
                }
            }
            PaintOperation::EndLayer => {
                end = Some(index);
                break;
            }
            PaintOperation::StartLayer(_) | PaintOperation::FastRoundedClip(_) => return None,
        }
    }
    let end = end?;
    scene
        .paint_operations
        .push(PaintOperation::StartLayer(*layer_bounds));
    if let Some(union) = union {
        let index = scene.paint_operations.len();
        let order = crate::fast::beyond_window::bands::order(scene, union, index);
        for (index, operation) in operations[..end].iter().enumerate().skip(1) {
            if let PaintOperation::Primitive(primitive) = operation
                && !clipped_away.contains(&index)
            {
                scene.fast_push_painted(primitive, order);
            }
        }
    }
    scene.paint_operations.push(PaintOperation::EndLayer);
    Some(end + 1)
}

#[inline]
pub(crate) fn push_layer_primitive(scene: &mut Scene, index: usize, order: DrawOrder) {
    use crate::scene::{PaintOperation, Primitive};
    let PaintOperation::Primitive(primitive) = &mut scene.paint_operations[index] else {
        return;
    };
    match primitive {
        Primitive::MonochromeSprite(sprite) => {
            sprite.order = order;
            scene.monochrome_sprites.push(*sprite);
        }
        Primitive::SubpixelSprite(sprite) => {
            sprite.order = order;
            scene.subpixel_sprites.push(*sprite);
        }
        _ => {
            set_draw_order(primitive, order);
            let primitive = primitive.clone();
            scene.push_primitive(primitive, order);
        }
    }
}
