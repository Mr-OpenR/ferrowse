//! Command-line entry point. Parses a local HTML file, lays it out and writes a PNG.
//! With `--tree` it prints the DOM instead.

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use css::Color;
use html5ever::parse_document;
use html5ever::tendril::TendrilSink;
use layout::{Estimate, TextMeasure};
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use paint::Canvas;
use text::Font;

/// Shortcut: page height is capped to bound memory; lift it when tiled output lands.
const MAX_HEIGHT: u32 = 16_384;
const DEFAULT_WIDTH: u32 = 800;
const USAGE: &str = "usage: ferrowse <file.html> [--out page.png] [--width 800] [--font file.ttf] [--window] [--tree]";

struct Options {
    input: PathBuf,
    output: Option<PathBuf>,
    width: u32,
    tree: bool,
    window: bool,
    font: Option<PathBuf>,
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut input = None;
    let mut output = None;
    let mut width = DEFAULT_WIDTH;
    let mut tree = false;
    let mut window = false;
    let mut font = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--out" => output = Some(PathBuf::from(iter.next().ok_or("--out needs a path")?)),
            "--width" => {
                width = iter
                    .next()
                    .ok_or("--width needs a number")?
                    .parse()
                    .map_err(|_| "--width must be a whole number".to_string())?;
            }
            "--tree" => tree = true,
            "--window" => window = true,
            "--font" => font = Some(PathBuf::from(iter.next().ok_or("--font needs a path")?)),
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            other => input = Some(PathBuf::from(other)),
        }
    }
    let input = input.ok_or(USAGE)?;
    Ok(Options {
        input,
        output,
        width,
        tree,
        window,
        font,
    })
}

/// Parse HTML bytes into our DOM. Parsing is lenient, as browsers are.
fn parse(html: &[u8]) -> dom::Node {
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
fn collect_css(node: &dom::Node) -> String {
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

fn print_tree(node: &dom::Node, depth: usize) {
    let indent = "  ".repeat(depth);
    match &node.kind {
        dom::NodeKind::Document => println!("{indent}#document"),
        dom::NodeKind::Element { tag, .. } => println!("{indent}<{tag}>"),
        dom::NodeKind::Text(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return;
            }
            println!("{indent}\"{trimmed}\"");
        }
    }
    for child in &node.children {
        print_tree(child, depth + 1);
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let opts = match parse_args(&args) {
        Ok(opts) => opts,
        Err(msg) => {
            eprintln!("ferrowse: {msg}");
            return ExitCode::from(2);
        }
    };
    let bytes = match fs::read(&opts.input) {
        Ok(bytes) => bytes,
        Err(err) => {
            eprintln!("ferrowse: cannot read {}: {err}", opts.input.display());
            return ExitCode::FAILURE;
        }
    };
    if opts.tree {
        print_tree(&parse(&bytes), 0);
        return ExitCode::SUCCESS;
    }
    let font = match &opts.font {
        Some(path) => match Font::load(path) {
            Ok(font) => Some(font),
            Err(err) => {
                eprintln!("ferrowse: {err}");
                return ExitCode::FAILURE;
            }
        },
        None => Font::system(),
    };
    if font.is_none() {
        eprintln!("ferrowse: no font found; drawing text as bars (use --font file.ttf)");
    }
    let canvas = render(&bytes, opts.width, font.as_ref());

    // --window alone only shows the page; --out also writes a PNG.
    if opts.window {
        let title = format!("ferrowse: {}", opts.input.display());
        if let Err(err) = window::show(&canvas, &title) {
            eprintln!("ferrowse: window: {err}");
            return ExitCode::FAILURE;
        }
    }
    if !opts.window || opts.output.is_some() {
        let output = opts.output.unwrap_or_else(|| {
            let stem = opts.input.file_stem().unwrap_or(OsStr::new("page"));
            PathBuf::from(stem).with_extension("png")
        });
        if let Err(err) = fs::write(&output, paint::encode_png(&canvas)) {
            eprintln!("ferrowse: cannot write {}: {err}", output.display());
            return ExitCode::FAILURE;
        }
        println!(
            "ferrowse: wrote {} ({}x{})",
            output.display(),
            canvas.width,
            canvas.height
        );
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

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
