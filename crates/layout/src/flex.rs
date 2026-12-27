//! Basic flexbox: row and column direction, grow, shrink, gap, justify-content
//! and align-items. Each item is laid out once, then moved and resized.
//! Shortcuts: a grow or shrink changes an item's box size but does not re-wrap its
//! content; flex-basis and wrapping are not supported.

use std::borrow::Cow;

use css::{Align, ComputedStyle, Display, Justify, Stylesheet};
use dom::{Node, NodeKind};

use crate::{block, shift_x, shift_y, LayoutBox, TextMeasure};

/// One flex item. Loose text becomes an anonymous block, as in CSS.
struct Item<'a> {
    node: Cow<'a, Node>,
    style: ComputedStyle,
}

fn items<'a>(node: &'a Node, sheet: &Stylesheet, parent: &ComputedStyle) -> Vec<Item<'a>> {
    let mut out = Vec::new();
    for child in &node.children {
        let node = match &child.kind {
            NodeKind::Element { .. } => Cow::Borrowed(child),
            NodeKind::Text(text) if !text.trim().is_empty() => {
                let mut anon = Node::element("div");
                anon.append(Node::text(text));
                Cow::Owned(anon)
            }
            _ => continue,
        };
        let style = css::compute(&node, sheet, parent);
        if style.display != Display::None {
            out.push(Item { node, style });
        }
    }
    out
}

/// Lay out the children of a flex container whose content box starts at (x, y)
/// and is `width` wide. `inner_h` is the content height when the container has one.
/// Returns the item boxes and the height the content needs.
pub(crate) fn layout(
    node: &Node,
    sheet: &Stylesheet,
    measure: &dyn TextMeasure,
    style: &ComputedStyle,
    (x, y): (f32, f32),
    width: f32,
    inner_h: Option<f32>,
) -> (Vec<LayoutBox>, f32) {
    let items = items(node, sheet, style);
    if items.is_empty() {
        return (Vec::new(), 0.0);
    }
    if style.flex_column {
        column(&items, sheet, measure, style, (x, y), width, inner_h)
    } else {
        row(&items, sheet, measure, style, (x, y), width)
    }
}

/// Sizes after grow or shrink. `base` and the result are outer sizes (margins included).
fn distribute(items: &[Item], base: &[f32], free: f32) -> Vec<f32> {
    let mut outer = base.to_vec();
    if free > 0.0 {
        let grow: f32 = items.iter().map(|i| i.style.flex_grow).sum();
        if grow > 0.0 {
            for (o, it) in outer.iter_mut().zip(items) {
                *o += free * it.style.flex_grow / grow;
            }
        }
    } else if free < 0.0 {
        let shrink: f32 = items
            .iter()
            .zip(base)
            .map(|(i, b)| i.style.flex_shrink * b)
            .sum();
        if shrink > 0.0 {
            for ((o, it), b) in outer.iter_mut().zip(items).zip(base) {
                *o += free * it.style.flex_shrink * b / shrink;
            }
        }
    }
    outer
}

/// Offset of the first item and extra space between items, for `justify-content`.
fn justify_offsets(justify: Justify, leftover: f32, count: usize) -> (f32, f32) {
    match justify {
        Justify::Start => (0.0, 0.0),
        Justify::Center => (leftover / 2.0, 0.0),
        Justify::End => (leftover, 0.0),
        Justify::SpaceBetween if count > 1 => (0.0, leftover / (count - 1) as f32),
        Justify::SpaceBetween => (0.0, 0.0),
    }
}

fn row(
    items: &[Item],
    sheet: &Stylesheet,
    measure: &dyn TextMeasure,
    style: &ComputedStyle,
    (x, y): (f32, f32),
    width: f32,
) -> (Vec<LayoutBox>, f32) {
    let gaps = style.gap * (items.len() - 1) as f32;
    let base: Vec<f32> = items
        .iter()
        .map(|it| {
            let s = &it.style;
            let content = s.width.unwrap_or_else(|| {
                measure.width(&it.node.text_content(), s.font_size) + 2.0 * s.padding
            });
            content + 2.0 * s.margin
        })
        .collect();
    let free = width - gaps - base.iter().sum::<f32>();
    let outer = distribute(items, &base, free);

    let used = outer.iter().sum::<f32>() + gaps;
    let (start, between) = justify_offsets(style.justify, (width - used).max(0.0), items.len());
    let mut cursor = x + start;
    let mut boxes: Vec<(LayoutBox, f32)> = Vec::new();
    for (it, o) in items.iter().zip(&outer) {
        if let Some((b, _)) = block(&it.node, sheet, measure, style, cursor, y, *o) {
            boxes.push((b, it.style.margin));
        }
        cursor += o + style.gap + between;
    }

    let line_h = boxes
        .iter()
        .map(|(b, m)| b.height + 2.0 * m)
        .fold(0.0, f32::max);
    for (b, m) in &mut boxes {
        let outer_h = b.height + 2.0 * *m;
        let dy = match style.align {
            Align::Stretch => {
                b.height = line_h - 2.0 * *m;
                0.0
            }
            Align::Start => 0.0,
            Align::Center => (line_h - outer_h) / 2.0,
            Align::End => line_h - outer_h,
        };
        shift_y(b, dy);
    }
    (boxes.into_iter().map(|(b, _)| b).collect(), line_h)
}

fn column(
    items: &[Item],
    sheet: &Stylesheet,
    measure: &dyn TextMeasure,
    style: &ComputedStyle,
    (x, y): (f32, f32),
    width: f32,
    inner_h: Option<f32>,
) -> (Vec<LayoutBox>, f32) {
    let gaps = style.gap * (items.len() - 1) as f32;
    // First pass: lay each item out at full width to learn its height.
    let mut boxes: Vec<(LayoutBox, f32)> = Vec::new();
    for it in items {
        if let Some((b, _)) = block(&it.node, sheet, measure, style, x, 0.0, width) {
            boxes.push((b, it.style.margin));
        }
    }
    let base: Vec<f32> = boxes.iter().map(|(b, m)| b.height + 2.0 * m).collect();
    let free = inner_h.map_or(0.0, |h| h - gaps - base.iter().sum::<f32>());
    let outer = distribute(items, &base, free);
    for ((b, m), o) in boxes.iter_mut().zip(&outer) {
        b.height = o - 2.0 * *m;
    }

    let used = outer.iter().sum::<f32>() + gaps;
    let leftover = inner_h.map_or(0.0, |h| (h - used).max(0.0));
    let (start, between) = justify_offsets(style.justify, leftover, items.len());
    let mut cursor = y + start;
    for ((b, m), o) in boxes.iter_mut().zip(&outer) {
        shift_y(b, cursor + *m - b.y);
        cursor += o + style.gap + between;
    }
    for (b, m) in &mut boxes {
        let outer_w = b.width + 2.0 * *m;
        let dx = match style.align {
            Align::Stretch | Align::Start => 0.0,
            Align::Center => (width - outer_w) / 2.0,
            Align::End => width - outer_w,
        };
        shift_x(b, dx);
    }
    (boxes.into_iter().map(|(b, _)| b).collect(), used)
}

#[cfg(test)]
mod tests {
    use crate::{layout, Estimate};
    use dom::{Node, NodeKind};

    fn classed(tag: &str, class: &str) -> Node {
        Node::new(NodeKind::Element {
            tag: tag.into(),
            attrs: vec![("class".into(), class.into())],
        })
    }

    fn flex_doc(container_css: &str, items: &[&str]) -> (Node, css::Stylesheet) {
        let mut doc = Node::new(NodeKind::Document);
        let mut wrap = Node::element("section");
        for item in items {
            wrap.append(Node::element(item));
        }
        doc.append(wrap);
        let sheet = css::parse(&format!(
            "section {{ display: flex; {container_css} }} div {{ height: 20px; width: 50px }}"
        ));
        (doc, sheet)
    }

    #[test]
    fn row_places_items_with_gap() {
        let (doc, sheet) = flex_doc("gap: 10px", &["div", "div", "div"]);
        let root = layout(&doc, &sheet, 400.0, &Estimate);
        let row = &root.children[0];
        let xs: Vec<f32> = row.children.iter().map(|b| b.x).collect();
        assert_eq!(xs, vec![0.0, 60.0, 120.0]);
    }

    #[test]
    fn row_grow_fills_free_space() {
        let sheet = css::parse("section { display: flex } .a { flex-grow: 1; height: 10px } .b { flex-grow: 3; height: 10px }");
        let mut doc = Node::new(NodeKind::Document);
        let mut wrap = Node::element("section");
        let a = classed("div", "a");
        let b = classed("div", "b");
        wrap.append(a);
        wrap.append(b);
        doc.append(wrap);
        let root = layout(&doc, &sheet, 400.0, &Estimate);
        let row = &root.children[0];
        assert_eq!(row.children[0].width, 100.0);
        assert_eq!(row.children[1].width, 300.0);
    }

    #[test]
    fn column_stacks_items_and_justify_center() {
        let (doc, sheet) = flex_doc(
            "flex-direction: column; height: 100px; justify-content: center",
            &["div", "div"],
        );
        let root = layout(&doc, &sheet, 400.0, &Estimate);
        let col = &root.children[0];
        assert_eq!(col.children[0].y, 30.0);
        assert_eq!(col.children[1].y, 50.0);
    }

    #[test]
    fn align_center_in_row_centres_cross_axis() {
        let sheet = css::parse("section { display: flex; align-items: center; } .t { height: 40px } .s { height: 10px }");
        let mut doc = Node::new(NodeKind::Document);
        let mut wrap = Node::element("section");
        let tall = classed("div", "t");
        let short = classed("div", "s");
        wrap.append(tall);
        wrap.append(short);
        doc.append(wrap);
        let root = layout(&doc, &sheet, 400.0, &Estimate);
        let row = &root.children[0];
        assert_eq!(row.children[1].y, 15.0);
    }
}
