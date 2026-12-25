use std::sync::Arc;

use super::{GAP_EM, apply, side};
use crate::engine::{
    AnalysisMode, BaseDirection, EngineScratch, FamilyStack, InlineBox, LineBreakConfig, ShapedParagraph, SpanInput,
};
use crate::engine::shaped::{ShapedParagraphBuilder, ShapedRun};
use crate::fonts::blob::FontBlob;
use crate::fonts::collection::FontCollection;

const INTER: &[u8] = include_bytes!("../../../rune/assets/Inter-Regular.ttf");
const SIZE: f32 = 12.0;

/// Inter alone, so Han shapes as missing glyphs: only where the gap lands is under test.
fn inter() -> FontCollection {
    let mut fonts = FontCollection::new();
    fonts.register_fonts(FontBlob::from_static(INTER), None);
    fonts
}

fn shape(fonts: &FontCollection, text: &str) -> Arc<ShapedParagraph> {
    let mut sans = FamilyStack::new();
    sans.push(fonts.family_id("Inter").expect("Inter registers"));
    EngineScratch::new().shape_paragraph(
        text,
        &SpanInput::plain(sans, SIZE),
        &[],
        &[],
        &[],
        BaseDirection::Auto,
        AnalysisMode::default(),
        LineBreakConfig::default(),
        true,
        fonts,
    )
}

fn builder(p: &ShapedParagraph) -> ShapedParagraphBuilder {
    let mut b = ShapedParagraphBuilder::new(p.text_len, p.base_level, p.quantize);
    b.runs.clone_from(&p.runs);
    b.run_style_indices.clone_from(&p.run_style_indices);
    b.clusters.clone_from(&p.clusters);
    b.glyphs.clone_from(&p.glyphs);
    b.faces.clone_from(&p.faces);
    b
}

/// The characters of `text` a gap follows, each with its run's growth checked against it.
fn gaps(fonts: &FontCollection, text: &str, boxes: &[InlineBox]) -> String {
    let plain = shape(fonts, text);
    let mut b = builder(&plain);
    apply(text, boxes, &mut b);
    let mut out = String::new();
    for (was, now) in plain.clusters.iter().zip(&b.clusters) {
        if now.advance != was.advance {
            assert!((now.advance - was.advance - SIZE * GAP_EM).abs() < 1e-3);
            out.push_str(&text[now.byte_range()]);
        }
    }
    let total = |runs: &[ShapedRun]| runs.iter().map(|r| r.advance).sum::<f32>();
    let grown = total(&b.runs) - total(&plain.runs);
    assert!((grown - out.chars().count() as f32 * SIZE * GAP_EM).abs() < 1e-2, "{text}: runs grew by {grown}");
    out
}

#[test]
fn a_gap_stands_only_where_cjk_meets_latin_without_a_space() {
    let fonts = inter();
    assert_eq!(gaps(&fonts, "用Rust写UI", &[]), "用t写");
    assert_eq!(gaps(&fonts, "第3章，共12章", &[]), "第3共2");
    assert_eq!(gaps(&fonts, "データはJSONです", &[]), "はN");
    // A space, punctuation, one script alone and Hangul keep what they have.
    for text in ["用 Rust 写", "（Rust）写，A", "只有中文", "only latin 12", "한국어ABC", "中１", "中😀A"] {
        assert_eq!(gaps(&fonts, text, &[]), "", "{text}");
    }
}

#[test]
fn a_box_at_the_seam_keeps_its_own_room() {
    let at = "用".len();
    let boxed = InlineBox::new(1, at, 8.0, 8.0);
    assert_eq!(gaps(&inter(), "用Rust写", &[boxed]), "t");
}

#[test]
fn the_long_vowel_mark_and_iteration_mark_are_cjk() {
    assert!(side('ー') == side('漢') && side('々') == side('漢') && side('漢').is_some());
    assert!(side('é') == side('7') && side('é').is_some());
    assert!(side('・').is_none() && side('%').is_none());
}
