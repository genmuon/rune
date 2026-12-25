//! [`rune_text::set_cjk_latin_gap`] end to end. It is a switch for the process, so it has a test
//! binary to itself.

use rune_core::tok::TextStyle;
use rune_text::{TextSystem, set_cjk_latin_gap};

const SIZE: f32 = 12.0;

fn width(ts: &mut TextSystem, text: &str, style: TextStyle) -> f32 {
    ts.layout_rich(text, &[], style, 1.0, None).width()
}

#[test]
fn text_that_grows_a_letter_at_a_time_ends_as_wide_as_the_same_text_whole() {
    set_cjk_latin_gap(true);
    let style = TextStyle::new(SIZE, 400.0);
    let whole = "用Rust写UI，延迟20ms以内，再用Swift写一遍界面，最后对比GPU占用和内存。".repeat(6);
    let mut ts = TextSystem::default();
    for (at, ch) in whole.char_indices() {
        let part = &whole[..at + ch.len_utf8()];
        let grown = width(&mut ts, part, style);
        // The whole text's system never saw a shorter one, so nothing is spliced.
        if at % 7 == 0 || at > whole.len() - 12 {
            let fresh = width(&mut TextSystem::default(), part, style);
            assert_eq!(grown.to_bits(), fresh.to_bits(), "{part}");
        }
    }

    // A gap at each side of the letters, none where spaces already stand.
    let mut fresh = TextSystem::default();
    let parts = width(&mut fresh, "用", style) + width(&mut fresh, "R", style) + width(&mut fresh, "写", style);
    let joined = width(&mut fresh, "用R写", style);
    assert!((joined - parts - SIZE / 3.0).abs() < 0.1, "{joined} against {parts}");
}
