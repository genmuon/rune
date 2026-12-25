//! [`MarkdownStyle::tidy_breaks`]: which paragraphs give up greedy lines, and when.

use super::render::{ParaJustify, capture_para_justifies};
use super::*;

type Doc = (String, bool, bool);

fn view((src, tidy, streaming): &Doc, _: &mut rune::Cx<Doc>) -> rune::El {
    let style = MarkdownStyle::neutral(false).tidy_breaks(*tidy);
    rune::col().w(320.0).child(Markdown::new(src.clone()).streaming(*streaming).render(&style))
}

fn modes(src: &str, tidy: bool, streaming: bool) -> Vec<ParaJustify> {
    let doc = (src.to_owned(), tidy, streaming);
    capture_para_justifies(|| rune::Runtime::new(doc, view, (360.0, 600.0), rune::Env::new(false, 1.0)).frame(0.0))
        .1
        .into_iter()
        .map(|(_, mode)| mode)
        .collect()
}

#[test]
fn prose_is_tidy_once_it_has_stopped_arriving() {
    use ParaJustify::{Ragged, Tidy};
    let src = "# 标题\n\n第一段已经写完。\n\n- 一项\n\n最后一段还在";
    assert_eq!(modes(src, false, false), [Ragged; 4]);
    assert_eq!(modes(src, true, false), [Tidy; 4]);
    assert_eq!(modes(src, true, true), [Tidy, Tidy, Tidy, Ragged]);
}
