//! Minimal DOM tree: the first slice of ferrowse.
//!
//! No parsing yet. The tree shape is the contract the HTML parser will fill in.

/// What a node is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeKind {
    Document,
    Element { tag: String },
    Text(String),
}

/// A node and its ordered children.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub kind: NodeKind,
    pub children: Vec<Node>,
}

impl Node {
    pub fn new(kind: NodeKind) -> Self {
        Node {
            kind,
            children: Vec::new(),
        }
    }

    pub fn element(tag: &str) -> Self {
        Node::new(NodeKind::Element {
            tag: tag.to_string(),
        })
    }

    pub fn text(content: &str) -> Self {
        Node::new(NodeKind::Text(content.to_string()))
    }

    pub fn append(&mut self, child: Node) {
        self.children.push(child);
    }

    /// Number of nodes in this subtree, including this one.
    pub fn count(&self) -> usize {
        1 + self.children.iter().map(Node::count).sum::<usize>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_includes_root_and_all_descendants() {
        let mut doc = Node::new(NodeKind::Document);
        let mut html = Node::element("html");
        html.append(Node::text("hello"));
        doc.append(html);
        assert_eq!(doc.count(), 3);
    }
}
