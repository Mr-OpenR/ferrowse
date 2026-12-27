//! CSS for ferrowse: a small parser, selector matching and the cascade.
//! Supported: compound selectors (type, `.class`, `#id`, `*`), the properties in
//! `ComputedStyle`, and px lengths. Anything else (combinators, at-rules,
//! pseudo-classes, other properties) is skipped, not an error.

use dom::Node;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const BLACK: Color = Color { r: 0, g: 0, b: 0 };
    pub const WHITE: Color = Color {
        r: 255,
        g: 255,
        b: 255,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    Block,
    Inline,
    Flex,
    None,
}

/// The `float` property. Only block-level boxes float.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Float {
    None,
    Left,
    Right,
}

/// `justify-content` for flex containers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Justify {
    Start,
    Center,
    End,
    SpaceBetween,
}

/// `align-items` for flex containers (cross axis).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Stretch,
    Start,
    Center,
    End,
}

/// The values layout needs for one element. Lengths are px.
#[derive(Debug, Clone, PartialEq)]
pub struct ComputedStyle {
    pub display: Display,
    pub color: Color,
    pub background: Option<Color>,
    pub font_size: f32,
    pub margin: f32,
    pub padding: f32,
    pub width: Option<f32>,
    pub height: Option<f32>,
    /// Flex containers: lay items out top to bottom instead of left to right.
    pub flex_column: bool,
    /// Flex items: share of free space taken.
    pub flex_grow: f32,
    /// Flex items: share of overflow given back.
    pub flex_shrink: f32,
    /// Flex containers: space between items, px.
    pub gap: f32,
    pub justify: Justify,
    pub align: Align,
    pub float: Float,
}

impl Default for ComputedStyle {
    fn default() -> Self {
        ComputedStyle {
            display: Display::Block,
            color: Color::BLACK,
            background: None,
            font_size: 16.0,
            margin: 0.0,
            padding: 0.0,
            width: None,
            height: None,
            flex_column: false,
            flex_grow: 0.0,
            flex_shrink: 1.0,
            gap: 0.0,
            justify: Justify::Start,
            align: Align::Stretch,
            float: Float::None,
        }
    }
}

/// A compound selector: optional tag, optional id, zero or more classes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
    pub tag: Option<String>,
    pub id: Option<String>,
    pub classes: Vec<String>,
}

impl Selector {
    /// (ids, classes, tags): higher wins, as in the CSS cascade.
    pub fn specificity(&self) -> (u32, u32, u32) {
        (
            u32::from(self.id.is_some()),
            self.classes.len() as u32,
            u32::from(self.tag.is_some()),
        )
    }

    pub fn matches(&self, node: &Node) -> bool {
        let Some(tag) = node.tag() else {
            return false;
        };
        if self.tag.as_deref().is_some_and(|t| t != tag) {
            return false;
        }
        if self
            .id
            .as_deref()
            .is_some_and(|id| node.attr("id") != Some(id))
        {
            return false;
        }
        let classes = node.attr("class").unwrap_or("");
        self.classes
            .iter()
            .all(|c| classes.split_whitespace().any(|have| have == c))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub selector: Selector,
    pub declarations: Vec<Declaration>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stylesheet {
    pub rules: Vec<Rule>,
}

/// Parse a stylesheet. Rules with unsupported selectors are dropped.
pub fn parse(css: &str) -> Stylesheet {
    let css = strip_comments(css);
    let mut rules = Vec::new();
    let mut rest = css.as_str();
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}').map(|i| open + i) else {
            break;
        };
        let declarations = parse_declarations(&rest[open + 1..close]);
        for part in rest[..open].split(',') {
            if let Some(selector) = parse_selector(part) {
                rules.push(Rule {
                    selector,
                    declarations: declarations.clone(),
                });
            }
        }
        rest = &rest[close + 1..];
    }
    Stylesheet { rules }
}

/// The computed style of `node`, given its parent's style.
pub fn compute(node: &Node, sheet: &Stylesheet, parent: &ComputedStyle) -> ComputedStyle {
    let mut style = defaults_for(node, parent);
    let mut matched: Vec<&Rule> = sheet
        .rules
        .iter()
        .filter(|rule| rule.selector.matches(node))
        .collect();
    // Stable sort: equal specificity keeps source order, so later rules win.
    matched.sort_by_key(|rule| rule.selector.specificity());
    for rule in matched {
        for declaration in &rule.declarations {
            apply(&mut style, declaration);
        }
    }
    style
}

/// Colors: #rgb, #rrggbb, and a short list of named colors.
pub fn parse_color(value: &str) -> Option<Color> {
    let v = value.trim().to_ascii_lowercase();
    if let Some(hex) = v.strip_prefix('#') {
        if !hex.is_ascii() {
            return None;
        }
        let digit = |i: usize| u8::from_str_radix(&hex[i..=i], 16).ok();
        let pair = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
        return match hex.len() {
            3 => Some(Color {
                r: digit(0)? * 17,
                g: digit(1)? * 17,
                b: digit(2)? * 17,
            }),
            6 => Some(Color {
                r: pair(0)?,
                g: pair(2)?,
                b: pair(4)?,
            }),
            _ => None,
        };
    }
    let (r, g, b) = match v.as_str() {
        "black" => (0, 0, 0),
        "white" => (255, 255, 255),
        "red" => (255, 0, 0),
        "green" => (0, 128, 0),
        "blue" => (0, 0, 255),
        "yellow" => (255, 255, 0),
        "orange" => (255, 165, 0),
        "gray" | "grey" => (128, 128, 128),
        "silver" => (192, 192, 192),
        "navy" => (0, 0, 128),
        _ => return None,
    };
    Some(Color { r, g, b })
}

/// A non-negative length in px. Accepts "12px", "12" and "0".
pub fn parse_px(value: &str) -> Option<f32> {
    let v = value.trim();
    let number = v.strip_suffix("px").unwrap_or(v);
    let px: f32 = number.trim().parse().ok()?;
    (px.is_finite() && px >= 0.0).then_some(px)
}

/// A non-negative number with no unit, for flex factors.
pub fn parse_number(value: &str) -> Option<f32> {
    let n: f32 = value.trim().parse().ok()?;
    (n.is_finite() && n >= 0.0).then_some(n)
}

fn first_token(value: &str) -> &str {
    value.split_whitespace().next().unwrap_or("")
}

fn strip_comments(css: &str) -> String {
    let mut out = String::new();
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        match rest[start + 2..].find("*/") {
            Some(end) => rest = &rest[start + 2 + end + 2..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Parse one compound selector. Returns None for anything unsupported.
fn parse_selector(text: &str) -> Option<Selector> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let mut sel = Selector {
        tag: None,
        id: None,
        classes: Vec::new(),
    };
    let mut kind = 'T';
    let mut name = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '*') {
            name.push(c);
        } else if c == '.' || c == '#' {
            flush_part(&mut sel, kind, &name)?;
            name.clear();
            kind = c;
        } else {
            // Combinators, attributes, pseudo-classes and spaces are not supported.
            return None;
        }
    }
    flush_part(&mut sel, kind, &name)?;
    Some(sel)
}

fn flush_part(sel: &mut Selector, kind: char, name: &str) -> Option<()> {
    match kind {
        'T' => {
            if !name.is_empty() && name != "*" {
                sel.tag = Some(name.to_ascii_lowercase());
            }
        }
        '.' => {
            if name.is_empty() {
                return None;
            }
            sel.classes.push(name.to_string());
        }
        _ => {
            if name.is_empty() {
                return None;
            }
            sel.id = Some(name.to_string());
        }
    }
    Some(())
}

fn parse_declarations(body: &str) -> Vec<Declaration> {
    body.split(';')
        .filter_map(|item| {
            let (name, value) = item.split_once(':')?;
            let name = name.trim().to_ascii_lowercase();
            let value = value.trim().trim_end_matches("!important").trim();
            (!name.is_empty() && !value.is_empty()).then(|| Declaration {
                name,
                value: value.to_string(),
            })
        })
        .collect()
}

/// Built-in defaults: which elements are hidden or inline, and a few heading sizes.
fn defaults_for(node: &Node, parent: &ComputedStyle) -> ComputedStyle {
    let mut style = ComputedStyle {
        color: parent.color,
        font_size: parent.font_size,
        ..ComputedStyle::default()
    };
    style.display = match node.tag() {
        Some("head" | "style" | "script" | "title" | "meta" | "link") => Display::None,
        Some("span" | "a" | "b" | "i" | "em" | "strong" | "code" | "small") => Display::Inline,
        _ => Display::Block,
    };
    match node.tag() {
        Some("body") => style.margin = 8.0,
        Some("h1") => style.font_size = 32.0,
        Some("h2") => style.font_size = 24.0,
        Some("h3") => style.font_size = 19.0,
        _ => {}
    }
    style
}

fn apply(style: &mut ComputedStyle, d: &Declaration) {
    let first = first_token(&d.value);
    match d.name.as_str() {
        "display" => {
            style.display = match d.value.as_str() {
                "block" => Display::Block,
                "inline" => Display::Inline,
                "flex" => Display::Flex,
                "none" => Display::None,
                _ => style.display,
            }
        }
        "flex-direction" => match d.value.as_str() {
            "row" => style.flex_column = false,
            "column" => style.flex_column = true,
            _ => {}
        },
        "float" => {
            style.float = match d.value.as_str() {
                "left" => Float::Left,
                "right" => Float::Right,
                "none" => Float::None,
                _ => style.float,
            }
        }
        "flex-grow" => {
            if let Some(n) = parse_number(&d.value) {
                style.flex_grow = n;
            }
        }
        "flex-shrink" => {
            if let Some(n) = parse_number(&d.value) {
                style.flex_shrink = n;
            }
        }
        // Shorthand for the common case: `flex: N` means grow N.
        "flex" => {
            if let Some(n) = parse_number(first_token(&d.value)) {
                style.flex_grow = n;
            }
        }
        "gap" => {
            if let Some(px) = parse_px(first_token(&d.value)) {
                style.gap = px;
            }
        }
        "justify-content" => {
            style.justify = match d.value.as_str() {
                "start" | "flex-start" => Justify::Start,
                "center" => Justify::Center,
                "end" | "flex-end" => Justify::End,
                "space-between" => Justify::SpaceBetween,
                _ => style.justify,
            }
        }
        "align-items" => {
            style.align = match d.value.as_str() {
                "stretch" => Align::Stretch,
                "start" | "flex-start" => Align::Start,
                "center" => Align::Center,
                "end" | "flex-end" => Align::End,
                _ => style.align,
            }
        }
        "color" => {
            if let Some(c) = parse_color(&d.value) {
                style.color = c;
            }
        }
        "background" | "background-color" => {
            if let Some(c) = parse_color(first) {
                style.background = Some(c);
            }
        }
        "font-size" => {
            if let Some(px) = parse_px(&d.value).filter(|px| *px > 0.0) {
                style.font_size = px;
            }
        }
        "margin" => {
            if let Some(px) = parse_px(first) {
                style.margin = px;
            }
        }
        "padding" => {
            if let Some(px) = parse_px(first) {
                style.padding = px;
            }
        }
        "width" => style.width = parse_px(&d.value),
        "height" => style.height = parse_px(&d.value),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn el(tag: &str, class: &str) -> Node {
        Node::new(dom::NodeKind::Element {
            tag: tag.to_string(),
            attrs: vec![("class".to_string(), class.to_string())],
        })
    }

    #[test]
    fn parses_grouped_selectors_into_separate_rules() {
        let sheet = parse("p, .note { color: red }");
        assert_eq!(sheet.rules.len(), 2);
        assert_eq!(sheet.rules[1].declarations[0].name, "color");
    }

    #[test]
    fn class_beats_tag_regardless_of_order() {
        let sheet = parse(".big { color: blue } p { color: #f00 }");
        let style = compute(&el("p", "big"), &sheet, &ComputedStyle::default());
        assert_eq!(style.color, Color { r: 0, g: 0, b: 255 });
    }

    #[test]
    fn later_rule_wins_at_equal_specificity() {
        let sheet = parse("p { color: red } p { color: green }");
        let style = compute(&el("p", ""), &sheet, &ComputedStyle::default());
        assert_eq!(style.color, Color { r: 0, g: 128, b: 0 });
    }

    #[test]
    fn unsupported_selectors_are_skipped() {
        assert!(parse("div p { color: red }").rules.is_empty());
        assert!(parse("a:hover { color: red }").rules.is_empty());
    }

    #[test]
    fn colors_and_lengths() {
        assert_eq!(parse_color("#0f0"), Some(Color { r: 0, g: 255, b: 0 }));
        assert_eq!(
            parse_color("#102030"),
            Some(Color {
                r: 16,
                g: 32,
                b: 48
            })
        );
        assert_eq!(parse_color("nope"), None);
        assert_eq!(parse_px("12px"), Some(12.0));
        assert_eq!(parse_px("-1px"), None);
        assert_eq!(parse_px("50%"), None);
    }

    #[test]
    fn hidden_by_default_head_and_style() {
        let style = compute(
            &el("style", ""),
            &Stylesheet::default(),
            &ComputedStyle::default(),
        );
        assert_eq!(style.display, Display::None);
    }
}
