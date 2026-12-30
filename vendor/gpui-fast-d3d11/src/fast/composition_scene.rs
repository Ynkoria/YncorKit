// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! Selection of the current finished scene for one composition surface.

use gpui::{ComposedSceneLayer, Scene};

/// `present` supplies the current frame's scene after `Frame::finish`.
/// Only the layer covering its full stream may borrow it; other layers must
/// have empty range lists and still replay and draw to clear their surfaces.
pub(super) fn whole_scene_layer<'a>(
    scene: &'a Scene,
    layers: &[ComposedSceneLayer],
) -> Option<(usize, &'a Scene)> {
    let mut target = None;
    for (index, layer) in layers.iter().enumerate() {
        if !layer.ranges.is_empty() {
            let [range] = layer.ranges.as_slice() else {
                return None;
            };
            if target.is_some() || range.start != 0 || range.end != scene.len() {
                return None;
            }
            target = Some((index, scene));
        }
    }
    target
}

