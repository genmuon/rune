//! The gap between Chinese or Japanese and Latin letters or digits that touch without a space
//! ([`crate::set_cjk_latin_gap`]), after CSS `text-autospace: normal`. It is room on the glyph
//! before the seam, so the text, what a copy takes and the shaping of either side stay as they are.

use rune_font::FontRef;
use rune_unicode::Script;

use super::InlineBox;
use super::shaped::{RUN_FLAG_IS_EMOJI, ShapedParagraphBuilder};
use super::unicode::UnicodeData;

/// The gap, in ems of the text before it.
const GAP_EM: f32 = 1.0 / 6.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Cjk,
    Latin,
}

fn side(ch: char) -> Option<Side> {
    if ch.is_ascii() {
        return ch.is_ascii_alphanumeric().then_some(Side::Latin);
    }
    if !ch.is_alphanumeric() {
        return None;
    }
    // The prolonged sound mark belongs to both kana, so its script is Common.
    if ch == 'ー' {
        return Some(Side::Cjk);
    }
    match UnicodeData::new().script(ch) {
        Script::Han | Script::Hiragana | Script::Katakana => Some(Side::Cjk),
        // A fullwidth letter is Latin by script, and carries its own room.
        Script::Latin | Script::Greek | Script::Cyrillic if !('\u{FF00}'..='\u{FFEF}').contains(&ch) => Some(Side::Latin),
        _ => None,
    }
}

/// The last cluster seen, when a gap may follow it.
struct Before {
    run: usize,
    cluster: usize,
    end: usize,
    side: Side,
}

/// Widens the clusters of `builder` that end where Chinese or Japanese meets Latin. `text` is the
/// whole paragraph, also when `builder` holds only a window of it.
///
/// Known limits: the gap is part of the character before the seam, so that character wraps when only
/// its gap doesn't fit, and an underline or fill that ends there runs on under the gap. A ligature
/// right before a seam gets none.
pub(super) fn apply(text: &str, inline_boxes: &[InlineBox], builder: &mut ShapedParagraphBuilder) {
    let mut before: Option<Before> = None;
    // Whether each face is fixed pitch, once asked: columns of code stay columns.
    let mut fixed: Vec<Option<bool>> = vec![None; builder.faces.len()];
    let mut widened: Option<usize> = None;
    for run in 0..builder.runs.len() {
        let r = builder.runs[run];
        if r.is_rtl() || r.flags & RUN_FLAG_IS_EMOJI != 0 {
            before = None;
            continue;
        }
        for cluster in r.cluster_range() {
            let start = builder.clusters[cluster].byte_start as usize;
            let here = text[start..].chars().next().and_then(side);
            if let (Some(b), Some(here)) = (&before, here)
                && b.side != here
                && b.end == start
                && !inline_boxes.iter().any(|x| x.index == start)
            {
                let latin = if here == Side::Latin { run } else { b.run };
                if !fixed_pitch(builder, latin, &mut fixed) {
                    widen(builder, b.run, b.cluster);
                    if widened.is_some_and(|w| w != b.run) {
                        resum(builder, widened);
                    }
                    widened = Some(b.run);
                }
            }
            before = here.map(|side| Before { run, cluster, end: start + byte_len(builder, cluster), side });
        }
    }
    // A window ends inside the paragraph: its last cluster may touch text the window leaves out.
    if let Some(b) = before
        && let Some(after) = text.get(b.end..).and_then(|t| t.chars().next()).and_then(side)
        && after != b.side
        && !inline_boxes.iter().any(|x| x.index == b.end)
        && !fixed_pitch(builder, b.run, &mut fixed)
    {
        widen(builder, b.run, b.cluster);
        if widened.is_some_and(|w| w != b.run) {
            resum(builder, widened);
        }
        widened = Some(b.run);
    }
    resum(builder, widened);
}

fn byte_len(builder: &ShapedParagraphBuilder, cluster: usize) -> usize {
    usize::from(builder.clusters[cluster].byte_len)
}

fn fixed_pitch(builder: &ShapedParagraphBuilder, run: usize, known: &mut [Option<bool>]) -> bool {
    let id = builder.runs[run].face_id as usize;
    *known[id].get_or_insert_with(|| {
        let face = &builder.faces[id];
        FontRef::from_index(face.blob.data(), face.index)
            .ok()
            .and_then(|f| f.post().ok())
            .is_some_and(|p| p.is_fixed_pitch)
    })
}

fn widen(builder: &mut ShapedParagraphBuilder, run: usize, cluster: usize) {
    let c = builder.clusters[cluster];
    if c.is_ligature_cont() {
        return;
    }
    let gap = builder.runs[run].font_size * GAP_EM;
    if !c.is_inline_glyph() {
        let Some(last) = c.glyph_len().checked_sub(1) else { return };
        builder.glyphs[c.glyph_data as usize + last].advance += gap;
    }
    builder.clusters[cluster].advance += gap;
}

/// Adds a widened run up again in the order the shaper does, so a window's run and the same run
/// shaped whole agree to the last bit.
fn resum(builder: &mut ShapedParagraphBuilder, run: Option<usize>) {
    let Some(run) = run else { return };
    let r = builder.runs[run];
    builder.runs[run].advance = super::incremental::sum_cluster_advances(
        &builder.clusters,
        &builder.ligature_advances,
        r.cluster_start as usize,
        r.cluster_end as usize,
    );
}

#[cfg(test)]
#[path = "cjk_gap_tests.rs"]
mod tests;
