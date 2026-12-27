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
/// Images are not loaded; use `render_with` for pages that have them.
pub fn render(html: &[u8], width: u32, font: Option<&Font>) -> Canvas {
    render_with(html, width, font, &|_| None)
}

/// Like `render`, but loads each `<img>` with `load(src)` and decodes it. A src that
/// fails to load or decode is left out, and its box is drawn empty.
pub fn render_with(
    html: &[u8],
    width: u32,
    font: Option<&Font>,
    load: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Canvas {
    let doc = parse(html);
    let sheet = css::parse(&collect_css(&doc));
    let mut images = paint::Images::new();
    collect_images(&doc, load, &mut images);
    let measure = Measure {
        font,
        images: &images,
    };
    let root = layout::layout(&doc, &sheet, width as f32, &measure);
    let height = ((root.y + root.height).ceil() as u32).clamp(1, MAX_HEIGHT);
    let mut canvas = Canvas::new(width, height, Color::WHITE);
    paint::paint(&mut canvas, &root, font, &images);
    canvas
}

/// Text is measured with the font when there is one, else with the estimate.
struct Measure<'a> {
    font: Option<&'a Font>,
    images: &'a paint::Images,
}

impl TextMeasure for Measure<'_> {
    fn width(&self, text: &str, size: f32) -> f32 {
        match self.font {
            Some(font) => TextMeasure::width(font, text, size),
            None => Estimate.width(text, size),
        }
    }

    fn image_size(&self, src: &str) -> Option<(f32, f32)> {
        self.images
            .get(src)
            .map(|img| (img.width as f32, img.height as f32))
    }
}

/// Load and decode every `<img>` source once.
fn collect_images(
    node: &dom::Node,
    load: &dyn Fn(&str) -> Option<Vec<u8>>,
    out: &mut paint::Images,
) {
    if node.tag() == Some("img") {
        if let Some(src) = node.attr("src") {
            if !out.contains_key(src) {
                if let Some(image) = load(src).and_then(|bytes| paint::decode_image(&bytes).ok()) {
                    out.insert(src.to_string(), image);
                }
            }
        }
    }
    for child in &node.children {
        collect_images(child, load, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn draws_a_loaded_image_at_its_intrinsic_size() {
        let mut red = paint::Canvas::new(2, 2, Color { r: 255, g: 0, b: 0 });
        red.fill_rect(0.0, 0.0, 2.0, 2.0, Color { r: 255, g: 0, b: 0 });
        let png = paint::encode_png(&red);
        let page = b"<body><img src=\"a.png\"></body>";
        let canvas = render_with(page, 100, None, &|src| {
            (src == "a.png").then(|| png.clone())
        });
        // body margin is 8px, so the image starts at (8, 8).
        let i = (8 * canvas.width as usize + 8) * 4;
        assert_eq!(&canvas.pixels[i..i + 3], &[255, 0, 0]);
    }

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
