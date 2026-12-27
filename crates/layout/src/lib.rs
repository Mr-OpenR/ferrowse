//! Layout for ferrowse: block flow, margins, padding, explicit sizes and
//! word-wrapped text lines. Simplified on purpose: no margin collapsing,
//! no floats, no positioning. Text width comes from a TextMeasure (fonts, or an estimate).

mod flex;

use css::{Color, ComputedStyle, Display, Float, Stylesheet};
use dom::{Node, NodeKind};

/// Glyph width as a fraction of the font size, used only by `Estimate`.
const CHAR_WIDTH: f32 = 0.5;
/// Line height as a multiple of the font size.
const LINE_HEIGHT: f32 = 1.25;

/// Measures text so layout can wrap it. Fonts implement this; `Estimate` does without one.
pub trait TextMeasure {
    /// Width in px of `text` at font size `size` px.
    fn width(&self, text: &str, size: f32) -> f32;
    /// Intrinsic (width, height) in px of the image at `src`, if it is loaded.
    fn image_size(&self, _src: &str) -> Option<(f32, f32)> {
        None
    }
}

/// Width estimate with no font: every character is `CHAR_WIDTH` em wide.
pub struct Estimate;

impl TextMeasure for Estimate {
    fn width(&self, text: &str, size: f32) -> f32 {
        text.chars().count() as f32 * size * CHAR_WIDTH
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum BoxKind {
    Block,
    /// An image, drawn from the page's decoded images under `src`.
    Image {
        src: String,
    },
    /// One wrapped line of text, at font size `size` px.
    Line {
        text: String,
        color: Color,
        size: f32,
    },
}

/// A positioned box in px. `x`/`y` is the top-left of the border box.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutBox {
    pub kind: BoxKind,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub background: Option<Color>,
    pub children: Vec<LayoutBox>,
}

/// Move a box and everything inside it.
pub(crate) fn shift_x(b: &mut LayoutBox, dx: f32) {
    b.x += dx;
    for child in &mut b.children {
        shift_x(child, dx);
    }
}

/// Move a box and everything inside it.
pub(crate) fn shift_y(b: &mut LayoutBox, dy: f32) {
    b.y += dy;
    for child in &mut b.children {
        shift_y(child, dy);
    }
}

/// Lay out the whole document into a viewport of the given width.
pub fn layout(
    root: &Node,
    sheet: &Stylesheet,
    viewport_width: f32,
    measure: &dyn TextMeasure,
) -> LayoutBox {
    match block(
        root,
        sheet,
        measure,
        &ComputedStyle::default(),
        0.0,
        0.0,
        viewport_width,
    ) {
        Some((root_box, _)) => root_box,
        None => LayoutBox {
            kind: BoxKind::Block,
            x: 0.0,
            y: 0.0,
            width: viewport_width,
            height: 0.0,
            background: None,
            children: Vec::new(),
        },
    }
}

/// Lay out one block at (x, y) inside `avail` px. Returns the box and the y where the next sibling starts.
pub(crate) fn block(
    node: &Node,
    sheet: &Stylesheet,
    measure: &dyn TextMeasure,
    parent: &ComputedStyle,
    x: f32,
    y: f32,
    avail: f32,
) -> Option<(LayoutBox, f32)> {
    let style = css::compute(node, sheet, parent);
    if style.display == Display::None {
        return None;
    }
    if node.tag() == Some("img") {
        return Some(image_box(node, &style, measure, x, y, avail));
    }
    let (m, p) = (style.margin, style.padding);
    let (border_x, border_y) = (x + m, y + m);
    let width = style.width.unwrap_or((avail - 2.0 * m).max(0.0));
    let content_x = border_x + p;
    let content_y = border_y + p;
    let content_w = (width - 2.0 * p).max(0.0);
    if style.display == Display::Flex {
        let inner_h = style.height.map(|h| (h - 2.0 * p).max(0.0));
        let (children, content_h) = flex::layout(
            node,
            sheet,
            measure,
            &style,
            (content_x, content_y),
            content_w,
            inner_h,
        );
        let height = style.height.unwrap_or(content_h + 2.0 * p);
        let flex_box = LayoutBox {
            kind: BoxKind::Block,
            x: border_x,
            y: border_y,
            width,
            height,
            background: style.background,
            children,
        };
        return Some((flex_box, border_y + height + m));
    }

    let mut children = Vec::new();
    let mut cursor = content_y;
    let mut run: Vec<Frag> = Vec::new();
    let mut floats: Option<FloatRow> = None;
    for child in &node.children {
        match &child.kind {
            NodeKind::Text(text) => {
                if !text.trim().is_empty() && floats.is_some() {
                    cursor = flush_text(
                        &mut run,
                        measure,
                        content_x,
                        cursor,
                        content_w,
                        &mut children,
                    );
                    clear_floats(&mut floats, &mut cursor);
                }
                run.push(Frag {
                    text: text.clone(),
                    color: style.color,
                    size: style.font_size,
                });
            }
            NodeKind::Element { .. } => {
                let child_style = css::compute(child, sheet, &style);
                match child_style.display {
                    Display::None => {}
                    Display::Inline => {
                        if !child.text_content().trim().is_empty() && floats.is_some() {
                            cursor = flush_text(
                                &mut run,
                                measure,
                                content_x,
                                cursor,
                                content_w,
                                &mut children,
                            );
                            clear_floats(&mut floats, &mut cursor);
                        }
                        collect_inline(child, sheet, &child_style, &mut run);
                    }
                    Display::Block | Display::Flex if child_style.float != Float::None => {
                        // shortcut: floats sit side by side in one row at the top of
                        // the flow; text and blocks after them start below the row,
                        // not beside it. A float without a width takes half the width.
                        if floats.is_none() {
                            cursor = flush_text(
                                &mut run,
                                measure,
                                content_x,
                                cursor,
                                content_w,
                                &mut children,
                            );
                            floats = Some(FloatRow {
                                top: cursor,
                                left: 0.0,
                                right: 0.0,
                                bottom: cursor,
                            });
                        }
                        let row = floats.as_mut().expect("float row was just opened");
                        let fw = child_style.width.unwrap_or(content_w / 2.0);
                        let x = if child_style.float == Float::Right {
                            row.right += fw;
                            content_x + content_w - row.right
                        } else {
                            row.left += fw;
                            content_x + row.left - fw
                        };
                        if let Some((child_box, next)) =
                            block(child, sheet, measure, &style, x, row.top, fw)
                        {
                            row.bottom = row.bottom.max(next);
                            children.push(child_box);
                        }
                    }
                    Display::Block | Display::Flex => {
                        cursor = flush_text(
                            &mut run,
                            measure,
                            content_x,
                            cursor,
                            content_w,
                            &mut children,
                        );
                        clear_floats(&mut floats, &mut cursor);
                        if let Some((child_box, next)) =
                            block(child, sheet, measure, &style, content_x, cursor, content_w)
                        {
                            children.push(child_box);
                            cursor = next;
                        }
                    }
                }
            }
            NodeKind::Document => {}
        }
    }
    cursor = flush_text(
        &mut run,
        measure,
        content_x,
        cursor,
        content_w,
        &mut children,
    );
    clear_floats(&mut floats, &mut cursor);

    let content_h = cursor - content_y;
    let height = style.height.unwrap_or(content_h + 2.0 * p);
    let block_box = LayoutBox {
        kind: BoxKind::Block,
        x: border_x,
        y: border_y,
        width,
        height,
        background: style.background,
        children,
    };
    Some((block_box, border_y + height + m))
}

/// The row of floats being placed at the top of the flow.
struct FloatRow {
    /// y where the row starts.
    top: f32,
    /// Width used by left floats and by right floats, from each edge.
    left: f32,
    right: f32,
    /// Bottom of the tallest float in the row.
    bottom: f32,
}

/// End the float row: normal flow resumes below it.
fn clear_floats(floats: &mut Option<FloatRow>, cursor: &mut f32) {
    if let Some(row) = floats.take() {
        *cursor = cursor.max(row.bottom);
    }
}

/// A run of text with the style it was written in.
struct Frag {
    text: String,
    color: Color,
    size: f32,
}

/// Text of an inline element and its inline descendants, each with its own style.
fn collect_inline(node: &Node, sheet: &Stylesheet, style: &ComputedStyle, out: &mut Vec<Frag>) {
    for child in &node.children {
        match &child.kind {
            NodeKind::Text(text) => out.push(Frag {
                text: text.clone(),
                color: style.color,
                size: style.font_size,
            }),
            NodeKind::Element { .. } => {
                let child_style = css::compute(child, sheet, style);
                if child_style.display != Display::None {
                    collect_inline(child, sheet, &child_style, out);
                }
            }
            NodeKind::Document => {}
        }
    }
}

/// One word, with the style of the fragment it starts in.
struct Token {
    text: String,
    color: Color,
    size: f32,
    space_before: bool,
}

/// Split fragments into words. A word can span fragments, so `<b>a</b>b` is one word.
fn tokens(frags: &[Frag]) -> Vec<Token> {
    let mut out = Vec::new();
    let mut cur: Option<Token> = None;
    let mut pending_space = false;
    for f in frags {
        for c in f.text.chars() {
            if c.is_whitespace() {
                out.extend(cur.take());
                pending_space = true;
            } else {
                let t = cur.get_or_insert_with(|| Token {
                    text: String::new(),
                    color: f.color,
                    size: f.size,
                    space_before: pending_space,
                });
                t.text.push(c);
                pending_space = false;
            }
        }
    }
    out.extend(cur);
    out
}

/// A piece of one line with a single style, placed `x` px from the line start.
struct Seg {
    text: String,
    color: Color,
    size: f32,
    x: f32,
}

/// An image's box: its CSS or HTML width and height, else its intrinsic size.
/// shortcut: images are block-level even inside text; no alt text is drawn.
fn image_box(
    node: &Node,
    style: &ComputedStyle,
    measure: &dyn TextMeasure,
    x: f32,
    y: f32,
    avail: f32,
) -> (LayoutBox, f32) {
    let src = node.attr("src").unwrap_or("").to_string();
    let attr = |name: &str| node.attr(name).and_then(|v| v.trim().parse::<f32>().ok());
    let (iw, ih) = measure.image_size(&src).unwrap_or((0.0, 0.0));
    let m = style.margin;
    let max_w = (avail - 2.0 * m).max(0.0);
    let w = style.width.or(attr("width")).unwrap_or(iw).min(max_w);
    let h = style
        .height
        .or(attr("height"))
        .unwrap_or(if iw > 0.0 { ih * w / iw } else { 0.0 });
    let (border_x, border_y) = (x + m, y + m);
    let b = LayoutBox {
        kind: BoxKind::Image { src },
        x: border_x,
        y: border_y,
        width: w,
        height: h,
        background: style.background,
        children: Vec::new(),
    };
    (b, border_y + h + m)
}

/// Wrap pending inline text into lines of at most `width` px. Words keep their own
/// style, so mixed-style text shares one line flow. Returns the y after the last line.
/// shortcut: each line is top-aligned with its tallest word, no baseline alignment; upgrade when fonts need it.
fn flush_text(
    run: &mut Vec<Frag>,
    measure: &dyn TextMeasure,
    x: f32,
    y: f32,
    width: f32,
    out: &mut Vec<LayoutBox>,
) -> f32 {
    let toks = tokens(&std::mem::take(run));

    // Greedy wrap: add words while the line still fits.
    let mut lines: Vec<Vec<Seg>> = Vec::new();
    let mut line: Vec<Seg> = Vec::new();
    let mut used = 0.0_f32;
    for tok in toks {
        let tw = measure.width(&tok.text, tok.size);
        let mut sw = if tok.space_before && !line.is_empty() {
            measure.width(" ", tok.size)
        } else {
            0.0
        };
        if !line.is_empty() && used + sw + tw > width {
            lines.push(std::mem::take(&mut line));
            used = 0.0;
            sw = 0.0;
        }
        used += sw;
        match line.last_mut() {
            Some(seg) if seg.color == tok.color && seg.size == tok.size => {
                if sw > 0.0 {
                    seg.text.push(' ');
                }
                seg.text.push_str(&tok.text);
            }
            _ => line.push(Seg {
                text: tok.text,
                color: tok.color,
                size: tok.size,
                x: used,
            }),
        }
        used += tw;
    }
    if !line.is_empty() {
        lines.push(line);
    }

    let mut cursor = y;
    for line in lines {
        let line_h = line
            .iter()
            .map(|seg| seg.size * LINE_HEIGHT)
            .fold(0.0, f32::max);
        for seg in line {
            let w = measure.width(&seg.text, seg.size).min(width);
            out.push(LayoutBox {
                kind: BoxKind::Line {
                    text: seg.text,
                    color: seg.color,
                    size: seg.size,
                },
                x: x + seg.x,
                y: cursor,
                width: w,
                height: line_h,
                background: None,
                children: Vec::new(),
            });
        }
        cursor += line_h;
    }
    cursor
}

#[cfg(test)]
mod tests {
    use super::*;
    use dom::NodeKind;

    fn el(tag: &str) -> Node {
        Node::element(tag)
    }

    #[test]
    fn stacks_blocks_vertically() {
        let sheet = css::parse("div { height: 50px }");
        let mut doc = Node::new(NodeKind::Document);
        doc.append(el("div"));
        doc.append(el("div"));
        let root = layout(&doc, &sheet, 200.0, &Estimate);
        assert_eq!(root.children.len(), 2);
        assert_eq!(root.children[0].height, 50.0);
        assert_eq!(root.children[1].y, 50.0);
    }

    #[test]
    fn wraps_text_to_the_width() {
        let mut doc = Node::new(NodeKind::Document);
        doc.append(Node::text("aaa bbb ccc ddd"));
        // 40px at 16px font: 8px per char, so 5 chars per line; "aaa bbb" is 7.
        let root = layout(&doc, &css::parse(""), 40.0, &Estimate);
        assert_eq!(root.children.len(), 4);
        assert!(root.children.iter().all(|line| line.width <= 40.0));
    }

    #[test]
    fn display_none_produces_no_box() {
        let mut doc = Node::new(NodeKind::Document);
        doc.append(el("p"));
        let root = layout(&doc, &css::parse("p { display: none }"), 100.0, &Estimate);
        assert!(root.children.is_empty());
    }

    #[test]
    fn margin_and_padding_shift_the_box() {
        let mut doc = Node::new(NodeKind::Document);
        doc.append(el("div"));
        let sheet = css::parse("div { margin: 10px; padding: 5px; height: 20px }");
        let root = layout(&doc, &sheet, 100.0, &Estimate);
        let b = &root.children[0];
        assert_eq!((b.x, b.y), (10.0, 10.0));
        assert_eq!(b.width, 80.0);
        assert_eq!(b.height, 20.0);
    }

    #[test]
    fn inline_spans_keep_their_style_on_one_line() {
        let sheet = css::parse(".r { color: #ff0000 }");
        let mut p = el("p");
        p.append(Node::text("Hi "));
        let mut span = Node::new(NodeKind::Element {
            tag: "span".into(),
            attrs: vec![("class".into(), "r".into())],
        });
        span.append(Node::text("red"));
        p.append(span);
        p.append(Node::text(" there"));
        let mut doc = Node::new(NodeKind::Document);
        doc.append(p);
        let root = layout(&doc, &sheet, 400.0, &Estimate);
        let segs = &root.children[0].children;
        assert_eq!(segs.len(), 3);
        assert!(segs.iter().all(|b| b.y == segs[0].y));
        let texts: Vec<&str> = segs
            .iter()
            .map(|b| match &b.kind {
                BoxKind::Line { text, .. } => text.as_str(),
                _ => "",
            })
            .collect();
        assert_eq!(texts, vec!["Hi", "red", "there"]);
        assert_ne!(
            segs[0].kind, segs[1].kind,
            "span should have its own colour"
        );
    }

    #[test]
    fn floats_sit_side_by_side_and_flow_resumes_below() {
        let sheet = css::parse(
            ".l { float: left; width: 100px; height: 50px } .r { float: right; width: 100px; height: 30px } p { height: 10px }",
        );
        let classed = |tag: &str, class: &str| {
            Node::new(NodeKind::Element {
                tag: tag.into(),
                attrs: vec![("class".into(), class.into())],
            })
        };
        let mut doc = Node::new(NodeKind::Document);
        doc.append(classed("div", "l"));
        doc.append(classed("div", "r"));
        doc.append(el("p"));
        let root = layout(&doc, &sheet, 400.0, &Estimate);
        assert_eq!(root.children[0].x, 0.0);
        assert_eq!(root.children[1].x, 300.0);
        assert_eq!(
            root.children[2].y, 50.0,
            "block starts below the tallest float"
        );
    }
}
