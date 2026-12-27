//! Engine: parses HTML, applies CSS, lays out and paints one page.
//! Shared by the desktop shell and the Android app.

use css::Color;
use html5ever::parse_document;
use html5ever::tendril::TendrilSink;
use layout::{Estimate, TextMeasure};
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use paint::Canvas;
use text::Font;

/// Shortcut: page height is capped to bound memory; lift it when tiled output lands.
pub const MAX_HEIGHT: u32 = 16_384;

/// Parse HTML bytes into our DOM. Parsing is lenient, as browsers are.
pub fn parse(html: &[u8]) -> dom::Node {
    let sink = parse_document(RcDom::default(), Default::default())
        .from_utf8()
        .one(html);
    convert(&sink.document).unwrap_or_else(|| dom::Node::new(dom::NodeKind::Document))
}

/// Copy the parser's tree into `dom::Node`. Comments and doctypes are dropped.
fn convert(handle: &Handle) -> Option<dom::Node> {
    let kind = match &handle.data {
        NodeData::Document => dom::NodeKind::Document,
        NodeData::Element { name, attrs, .. } => dom::NodeKind::Element {
            tag: name.local.to_string(),
            attrs: attrs
                .borrow()
                .iter()
                .map(|a| (a.name.local.to_string(), a.value.to_string()))
                .collect(),
        },
        NodeData::Text { contents } => dom::NodeKind::Text(contents.borrow().to_string()),
        _ => return None,
    };
    let mut node = dom::Node::new(kind);
    for child in handle.children.borrow().iter() {
        if let Some(c) = convert(child) {
            node.append(c);
        }
    }
    Some(node)
}

/// Concatenate the text of every <style> element, in document order.
pub fn collect_css(node: &dom::Node) -> String {
    let mut css = String::new();
    if node.tag() == Some("style") {
        css.push_str(&node.text_content());
        css.push('\n');
    }
    for child in &node.children {
        css.push_str(&collect_css(child));
    }
    css
}

/// Parse, style, lay out and paint one page. Without a font, text is drawn as bars.
pub fn render(html: &[u8], width: u32, font: Option<&Font>) -> Canvas {
    let doc = parse(html);
    let sheet = css::parse(&collect_css(&doc));
    let estimate = Estimate;
    let measure: &dyn TextMeasure = match font {
        Some(font) => font,
        None => &estimate,
    };
    let root = layout::layout(&doc, &sheet, width as f32, measure);
    let height = ((root.y + root.height).ceil() as u32).clamp(1, MAX_HEIGHT);
    let mut canvas = Canvas::new(width, height, Color::WHITE);
    paint::paint(&mut canvas, &root, font);
    canvas
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn find<'a>(node: &'a dom::Node, tag: &str) -> Option<&'a dom::Node> {
        if node.tag() == Some(tag) {
            return Some(node);
        }
        node.children.iter().find_map(|c| find(c, tag))
    }

    fn fnv1a(bytes: &[u8]) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        hash
    }

    /// Golden hash of the rendered example page at 800px. Update it only when rendering changes on purpose.
    const GOLDEN_HELLO: u64 = 2_745_938_640_752_700_453;

    #[test]
    fn parses_a_paragraph_into_a_tree() {
        // #document > html > (head, body > p > "hi")
        assert_eq!(parse(b"<p>hi</p>").count(), 6);
    }

    #[test]
    fn keeps_attributes_for_selectors() {
        let doc = parse(b"<p class=\"note\" id=\"x\">hi</p>");
        let p = find(&doc, "p").expect("p element");
        assert_eq!(p.attr("class"), Some("note"));
        assert_eq!(p.attr("id"), Some("x"));
    }

    #[test]
    fn collects_style_text_from_the_head() {
        let doc = parse(b"<html><head><style>p { color: red }</style></head></html>");
        assert!(collect_css(&doc).contains("p { color: red }"));
    }

    #[test]
    fn text_with_a_system_font_draws_dark_pixels() {
        let Some(font) = Font::system() else {
            eprintln!("no system font on this machine; skipping");
            return;
        };
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/hello.html");
        let html = fs::read(path).expect("example page");
        let canvas = render(&html, 800, Some(&font));
        let dark = canvas
            .pixels
            .chunks(4)
            .filter(|px| px[0] < 80 && px[1] < 80 && px[2] < 80)
            .count();
        assert!(dark > 500, "expected glyph pixels, found {dark}");
    }

    #[test]
    fn renders_the_example_page_to_a_fixed_width_canvas() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/hello.html");
        let html = fs::read(path).expect("example page");
        let canvas = render(&html, 800, None);
        assert_eq!(canvas.width, 800);
        assert!(canvas.height > 100);
        assert_eq!(
            fnv1a(&canvas.pixels),
            GOLDEN_HELLO,
            "rendered pixels changed"
        );
    }
}
