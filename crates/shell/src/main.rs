//! Command-line entry point. Renders nothing yet; it proves the workspace links.

fn main() {
    let doc = dom::Node::new(dom::NodeKind::Document);
    println!(
        "ferrowse {}: {} node(s) in an empty document",
        env!("CARGO_PKG_VERSION"),
        doc.count()
    );
}
