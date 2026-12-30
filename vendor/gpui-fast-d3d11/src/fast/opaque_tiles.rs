// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! Which polychrome atlas tiles are opaque, for overdraw culling
//! ([`crate::fast::occlusion`]): an image whose every pixel is opaque, drawn
//! at full opacity with square corners, hides what is under it.
//!
//! The atlas records each polychrome tile as it uploads it (its alpha
//! scanned once), forgets it when the tile is removed, and records it anew
//! when its space is reused. Where culling is off (on a GPU adapter) nothing
//! is scanned: the renderer turns tracking off ([`DirectXAtlas::track_opaque_tiles`]).

use std::collections::HashSet;

use gpui::{AtlasTextureId, AtlasTextureKind, AtlasTile};

use crate::directx_atlas::DirectXAtlas;

/// The atlas's opaque polychrome tiles.
#[derive(Default)]
pub(crate) struct OpaqueTiles {
    off: bool,
    tiles: HashSet<(AtlasTextureId, u32)>,
}

impl OpaqueTiles {
    /// Records whether `tile`, just uploaded with `bytes` (BGRA, alpha
    /// last), is opaque.
    pub(crate) fn record(&mut self, kind: AtlasTextureKind, tile: &AtlasTile, bytes: &[u8]) {
        if self.off || kind != AtlasTextureKind::Polychrome {
            return;
        }
        let key = (tile.texture_id, tile.tile_id.0);
        if bytes
            .iter()
            .skip(3)
            .step_by(4)
            .all(|&alpha| alpha == u8::MAX)
        {
            self.tiles.insert(key);
        } else {
            self.tiles.remove(&key);
        }
    }

    pub(crate) fn forget(&mut self, tile: &AtlasTile) {
        self.tiles.remove(&(tile.texture_id, tile.tile_id.0));
    }

    pub(crate) fn clear(&mut self) {
        self.tiles.clear();
    }
}

impl DirectXAtlas {
    /// Whether every pixel of `tile`, a polychrome tile, is opaque.
    pub(crate) fn is_opaque(&self, tile: &AtlasTile) -> bool {
        let state = self.state.lock();
        let opaque = &state.backend.fast_opaque_tiles;
        !opaque.off && opaque.tiles.contains(&(tile.texture_id, tile.tile_id.0))
    }

    /// Turns the recording of opaque tiles on or off (off forgets them).
    pub(crate) fn track_opaque_tiles(&self, on: bool) {
        let mut state = self.state.lock();
        let opaque = &mut state.backend.fast_opaque_tiles;
        opaque.off = !on;
        if !on {
            opaque.tiles.clear();
        }
    }
}

