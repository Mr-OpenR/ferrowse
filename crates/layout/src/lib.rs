//! Layout for ferrowse: block flow, margins, padding, explicit sizes and
//! word-wrapped text lines. Simplified on purpose: no margin collapsing,
//! no floats, no positioning. Text width is an estimate (see CHAR_WIDTH).

use css::{Color, ComputedStyle, Display, Stylesheet};
use dom::{Node, NodeKind};

/// Shortcut: glyph width estimated as a fraction of the font size, until real font metrics exist.
const CHAR_WIDTH: f32 = 0.5;
/// Line height as a multiple of the font size.
const LINE_HEIGHT: f32 = 1.25;

#[derive(Debug, Clone, PartialEq)]
pub enum BoxKind {
    Block,
    /// One wrapped line of text.
    Line {
        text: String,
        color: Color,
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

/// Lay out the whole document into a viewport of the given width.
pub fn layout(root: &Node, sheet: &Stylesheet, viewport_width: f32) -> LayoutBox {
    match block(
        root,
        sheet,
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
fn block(
    node: &Node,
    sheet: &Stylesheet,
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
                    Display::Block => {
                        cursor = flush_text(
                            &mut run,
                            &style,
                            content_x,
                            cursor,
                            content_w,
                            &mut children,
                        );
                        if let Some((child_box, next)) =
                            block(child, sheet, &style, content_x, cursor, content_w)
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
    x: f32,
    y: f32,
    width: f32,
    out: &mut Vec<LayoutBox>,
) -> f32 {
    let text = std::mem::take(run);
    let line_h = style.font_size * LINE_HEIGHT;
    let char_w = style.font_size * CHAR_WIDTH;
    let max_chars = ((width / char_w).floor() as usize).max(1);

    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let next_len = if line.is_empty() {
            word.chars().count()
        } else {
            line.chars().count() + 1 + word.chars().count()
        };
        if !line.is_empty() && next_len > max_chars {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }

    let mut cursor = y;
    for line in lines {
        let chars = line.chars().count() as f32;
        out.push(LayoutBox {
            kind: BoxKind::Line {
                text: line,
                color: style.color,
            },
            x,
            y: cursor,
            width: (chars * char_w).min(width),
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
        let root = layout(&doc, &sheet, 200.0);
        assert_eq!(root.children.len(), 2);
        assert_eq!(root.children[0].height, 50.0);
        assert_eq!(root.children[1].y, 50.0);
    }

    #[test]
    fn wraps_text_to_the_width() {
        let mut doc = Node::new(NodeKind::Document);
        doc.append(Node::text("aaa bbb ccc ddd"));
        // 40px at 16px font: 8px per char, so 5 chars per line; "aaa bbb" is 7.
        let root = layout(&doc, &css::parse(""), 40.0);
        assert_eq!(root.children.len(), 4);
        assert!(root.children.iter().all(|line| line.width <= 40.0));
    }

    #[test]
    fn display_none_produces_no_box() {
        let mut doc = Node::new(NodeKind::Document);
        doc.append(el("p"));
        let root = layout(&doc, &css::parse("p { display: none }"), 100.0);
        assert!(root.children.is_empty());
    }

    #[test]
    fn margin_and_padding_shift_the_box() {
        let mut doc = Node::new(NodeKind::Document);
        doc.append(el("div"));
        let sheet = css::parse("div { margin: 10px; padding: 5px; height: 20px }");
        let root = layout(&doc, &sheet, 100.0);
        let b = &root.children[0];
        assert_eq!((b.x, b.y), (10.0, 10.0));
        assert_eq!(b.width, 80.0);
        assert_eq!(b.height, 20.0);
    }
}
