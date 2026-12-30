// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! Wrapping right-to-left and mixed-direction text in reading order
//! (gpui-kit#3442).
//!
//! The platform shapes a whole paragraph as one line, its glyphs in display
//! order: a paragraph that opens with Arabic is laid out right to left, its
//! opening at the right end. `LineLayout::compute_wrap_boundaries` cuts that
//! line into rows from left to right, so the opening lands on the last row
//! and the closing punctuation opens the first one.
//!
//! Lines are broken in reading order instead (UAX #9 section 3.4): each row
//! takes the next stretch of text that fits, at the line break opportunities
//! of UAX #14, measured by the advances of its glyphs, and keeps those
//! glyphs in the order the whole paragraph displays them. Taking the glyphs
//! of a stretch of text in the paragraph's display order is the same as
//! reordering the stretch on its own with the paragraph's embedding levels
//! (rule L2), so every row reads as it should without shaping it again.
//!
//! The rows are laid end to end in one line, each row's glyphs contiguous, so
//! the wrapped layout keeps upstream's shape: a row is the glyphs between two
//! wrap boundaries. Text without right-to-left characters is left as
//! upstream wraps it.

use crate::text_system::LineWrapper;
use crate::{LineLayout, Pixels, ShapedRun, WrapBoundary, px};
use smallvec::SmallVec;
use std::sync::Arc;

/// Rewraps `layout`, which upstream wrapped at `boundaries`, in reading
/// order when `text` holds right-to-left characters.
pub(crate) fn wrap_in_reading_order(
    layout: Arc<LineLayout>,
    boundaries: SmallVec<[WrapBoundary; 1]>,
    text: &str,
    wrap_width: Option<Pixels>,
    max_lines: Option<usize>,
) -> (Arc<LineLayout>, SmallVec<[WrapBoundary; 1]>) {
    match wrap_width {
        Some(wrap_width) if !boundaries.is_empty() && has_rtl(text) => {
            let (layout, boundaries) = rewrap(&layout, text, wrap_width, max_lines);
            (Arc::new(layout), boundaries)
        }
        _ => (layout, boundaries),
    }
}

/// Whether `text` holds characters written right to left: Hebrew, Arabic,
/// Syriac, Thaana, N'Ko and the other scripts of their blocks, their
/// presentation forms, or an explicit right-to-left mark or embedding.
fn has_rtl(text: &str) -> bool {
    !text.is_ascii()
        && text.chars().any(|c| {
            matches!(
                c,
                '\u{0590}'..='\u{08FF}'
                    | '\u{200F}'
                    | '\u{202B}'
                    | '\u{202E}'
                    | '\u{2067}'
                    | '\u{FB1D}'..='\u{FDFF}'
                    | '\u{FE70}'..='\u{FEFF}'
                    | '\u{10800}'..='\u{10FFF}'
                    | '\u{1E800}'..='\u{1EFFF}'
            )
        })
}

/// A glyph of the shaped line, in display order.
struct Placed {
    run_ix: usize,
    glyph_ix: usize,
    /// How far the next glyph in display order starts after this one.
    advance: Pixels,
}

fn rewrap(
    layout: &LineLayout,
    text: &str,
    wrap_width: Pixels,
    max_lines: Option<usize>,
) -> (LineLayout, SmallVec<[WrapBoundary; 1]>) {
    // The glyphs in display order, left to right.
    let mut placed: Vec<(Pixels, usize, usize)> = layout
        .runs
        .iter()
        .enumerate()
        .flat_map(|(run_ix, run)| {
            run.glyphs
                .iter()
                .enumerate()
                .map(move |(glyph_ix, glyph)| (glyph.position.x, run_ix, glyph_ix))
        })
        .collect();
    placed.sort_by(|a, b| a.0.0.total_cmp(&b.0.0));
    let placed: Vec<Placed> = placed
        .iter()
        .enumerate()
        .map(|(ix, &(x, run_ix, glyph_ix))| {
            let next_x = placed.get(ix + 1).map_or(layout.width, |next| next.0);
            Placed {
                run_ix,
                glyph_ix,
                advance: (next_x - x).max(px(0.)),
            }
        })
        .collect();
    let index_of = |glyph: &Placed| layout.runs[glyph.run_ix].glyphs[glyph.glyph_ix].index;

    // The clusters in reading order: the text index each starts at and the
    // width of its glyphs.
    let mut clusters: Vec<(usize, Pixels)> = placed
        .iter()
        .map(|glyph| (index_of(glyph), glyph.advance))
        .collect();
    clusters.sort_by_key(|(index, _)| *index);
    clusters.dedup_by(|cluster, previous| {
        let same = cluster.0 == previous.0;
        if same {
            previous.1 += cluster.1;
        }
        same
    });

    // Where each row starts, as a position in `clusters`.
    let mut breaks = LineWrapper::break_indices(text).peekable();
    let mut row_starts = vec![0];
    let mut row_start = 0;
    let mut row_width = px(0.);
    let mut last_break = None;
    for (ix, &(index, width)) in clusters.iter().enumerate() {
        while breaks.next_if(|at| *at < index).is_some() {}
        if ix > row_start && breaks.peek() == Some(&index) {
            last_break = Some(ix);
        }
        row_width += width;
        // Trailing white space hangs past the end of its row.
        if text[index..].starts_with(char::is_whitespace) {
            continue;
        }
        if row_width > wrap_width && ix > row_start {
            if max_lines.is_some_and(|max_lines| row_starts.len() >= max_lines) {
                break;
            }
            row_start = last_break.take().unwrap_or(ix);
            row_starts.push(row_start);
            row_width = clusters[row_start..=ix]
                .iter()
                .map(|(_, width)| *width)
                .sum();
        }
    }
    let row_text_starts: Vec<usize> = row_starts.iter().map(|ix| clusters[*ix].0).collect();

    // Each row's glyphs, in display order, rows laid end to end.
    let mut rows: Vec<Vec<&Placed>> = vec![Vec::new(); row_starts.len()];
    for glyph in &placed {
        let row = row_text_starts.partition_point(|start| *start <= index_of(glyph)) - 1;
        rows[row].push(glyph);
    }
    let mut runs: Vec<ShapedRun> = Vec::new();
    let mut boundaries = SmallVec::new();
    let mut x = px(0.);
    for (row_ix, row) in rows.iter().enumerate() {
        let mut previous_run = None;
        for glyph in row {
            if previous_run != Some(glyph.run_ix) {
                if previous_run.is_none() && row_ix > 0 {
                    boundaries.push(WrapBoundary {
                        run_ix: runs.len(),
                        glyph_ix: 0,
                    });
                }
                previous_run = Some(glyph.run_ix);
                runs.push(ShapedRun {
                    font_id: layout.runs[glyph.run_ix].font_id,
                    glyphs: Default::default(),
                });
            }
            let mut shaped = layout.runs[glyph.run_ix].glyphs[glyph.glyph_ix].clone();
            shaped.position.x = x;
            x += glyph.advance;
            runs.last_mut().unwrap().glyphs.push(shaped);
        }
    }

    let layout = LineLayout {
        font_size: layout.font_size,
        width: x,
        ascent: layout.ascent,
        descent: layout.descent,
        runs,
        len: layout.len,
    };
    (layout, boundaries)
}

