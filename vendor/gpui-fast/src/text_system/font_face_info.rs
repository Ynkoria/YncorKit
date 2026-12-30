// Modified by YNCOR for YncorKit.
use std::ops::Deref;

use crate::{FallbackFontClass, GlyphId};

/// What a text system needs to know about a font face to shape with it, read from the face's
/// OpenType tables: which of its glyphs to draw in color, and which class of fallback font
/// stands in for it when it lacks a glyph.
///
/// A face whose tables can't be read has no color glyphs and is proportional.
#[derive(Clone, Debug, Default)]
pub struct FontFaceInfo {
    color_glyphs: Box<[u16]>,
    fallback_class: FallbackFontClass,
}

impl FontFaceInfo {
    /// Reads a face from its individual tables. `table` returns the table with the given tag, if
    /// the face has it. Only glyphs made of solid color layers count as color glyphs.
    pub fn from_tables<T: Deref<Target = [u8]>>(
        mut table: impl FnMut([u8; 4]) -> Option<T>,
    ) -> Self {
        let has_fixed_width = table(*b"post")
            .and_then(|post| number(&post, 12))
            .is_some_and(|flag| flag != 0);
        let layers = table(*b"COLR").filter(|_| table(*b"CPAL").is_some());
        Self {
            color_glyphs: layers.and_then(|colr| layered_glyphs(&colr)).unwrap_or_default(),
            fallback_class: if has_fixed_width {
                FallbackFontClass::Monospace
            } else {
                FallbackFontClass::Proportional
            },
        }
    }

    /// Returns whether the rasterizer draws `glyph_id` in color.
    pub fn is_color_glyph(&self, glyph_id: GlyphId) -> bool {
        u16::try_from(glyph_id.0)
            .is_ok_and(|glyph_id| self.color_glyphs.binary_search(&glyph_id).is_ok())
    }

    /// Returns the class of fallback font that stands in for this face, from the `isFixedPitch`
    /// field of its `post` table.
    pub fn fallback_class(&self) -> FallbackFontClass {
        self.fallback_class
    }
}

fn number(table: &[u8], start: usize) -> Option<u32> {
    let bytes = table.get(start..)?.first_chunk()?;
    Some(u32::from_be_bytes(*bytes))
}

/// The glyphs of a `COLR` table's version 0 base glyph records, in ascending order.
fn layered_glyphs(colr: &[u8]) -> Option<Box<[u16]>> {
    const RECORD: usize = 6;

    let count = number(colr, 0)? & 0xffff;
    let start = number(colr, 4)?;
    let records = colr.get(start as usize..)?.chunks_exact(RECORD);
    let mut glyphs: Vec<u16> = records
        .take(count as usize)
        .map(|record| u16::from_be_bytes([record[0], record[1]]))
        .collect();
    glyphs.sort_unstable();
    Some(glyphs.into())
}
