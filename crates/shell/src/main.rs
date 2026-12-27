//! Command-line entry point: parses a local HTML file and prints its DOM tree.
//! Pixel rendering comes in a later stage (see README roadmap).

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use html5ever::parse_document;
use html5ever::tendril::TendrilSink;
use markup5ever_rcdom::{Handle, NodeData, RcDom};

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
        NodeData::Element { name, .. } => dom::NodeKind::Element {
            tag: name.local.to_string(),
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

fn print_tree(node: &dom::Node, depth: usize) {
    let indent = "  ".repeat(depth);
    match &node.kind {
        dom::NodeKind::Document => println!("{indent}#document"),
        dom::NodeKind::Element { tag } => println!("{indent}<{tag}>"),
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
    let Some(path) = env::args().nth(1).map(PathBuf::from) else {
        eprintln!("usage: ferrowse <file.html>");
        return ExitCode::from(2);
    };
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(err) => {
            eprintln!("ferrowse: cannot read {}: {err}", path.display());
            return ExitCode::FAILURE;
        }
    };
    print_tree(&parse(&bytes), 0);
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_paragraph_into_a_tree() {
        let doc = parse(b"<p>hi</p>");
        // #document > html > (head, body > p > "hi")
        assert_eq!(doc.count(), 6);
        assert!(doc.children.len() == 1);
    }
}
