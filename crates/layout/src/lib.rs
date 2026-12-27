//! Layout for ferrowse: block flow, margins, padding, explicit sizes and
//! word-wrapped text lines. Simplified on purpose: no margin collapsing,
//! no floats, no positioning. Text width comes from a TextMeasure (fonts, or an estimate).

mod flex;

use css::{Color, ComputedStyle, Display, Stylesheet};
use dom::{Node, NodeKind};

/// Glyph width as a fraction of the font size, used only by `Estimate`.
const CHAR_WIDTH: f32 = 0.5;
/// Line height as a multiple of the font size.
const LINE_HEIGHT: f32 = 1.25;

/// Measures text so layout can wrap it. Fonts implement this; `Estimate` does without one.
pub trait TextMeasure {
    /// Width in px of `text` at font size `size` px.
    fn width(&self, text: &str, size: f32) -> f32;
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
    let mut run = String::new();
    for child in &node.children {
        match &child.kind {
            NodeKind::Text(text) => run.push_str(text),
            NodeKind::Element { .. } => {
                let child_style = css::compute(child, sheet, &style);
                match child_style.display {
                    Display::None => {}
                    Display::Inline => run.push_str(&child.text_content()),
                    Display::Block | Display::Flex => {
                        cursor = flush_text(
                            &mut run,
                            &style,
                            measure,
                            content_x,
                            cursor,
                            content_w,
                            &mut children,
                        );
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
        &style,
        measure,
        content_x,
        cursor,
        content_w,
        &mut children,
    );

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

/// Wrap pending inline text into lines of at most `width` px. Returns the y after the last line.
fn flush_text(
    run: &mut String,
    style: &ComputedStyle,
    measure: &dyn TextMeasure,
    x: f32,
    y: f32,
    width: f32,
    out: &mut Vec<LayoutBox>,
) -> f32 {
    let text = std::mem::take(run);
    let size = style.font_size;
    let line_h = size * LINE_HEIGHT;

    // Greedy wrap: add words while the measured line still fits.
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if !line.is_empty() && measure.width(&candidate, size) > width {
            lines.push(std::mem::take(&mut line));
            line.push_str(word);
        } else {
            line = candidate;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }

    let mut cursor = y;
    for line in lines {
        let line_w = measure.width(&line, size).min(width);
        out.push(LayoutBox {
            kind: BoxKind::Line {
                text: line,
                color: style.color,
                size,
            },
            x,
            y: cursor,
            width: line_w,
            height: line_h,
            background: None,
            children: Vec::new(),
        });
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
}
