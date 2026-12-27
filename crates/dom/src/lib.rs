//! Minimal DOM tree: the document model every other stage reads.

/// What a node is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeKind {
    Document,
    Element {
        tag: String,
        attrs: Vec<(String, String)>,
    },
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
            attrs: Vec::new(),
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

    /// The tag name, for elements.
    pub fn tag(&self) -> Option<&str> {
        match &self.kind {
            NodeKind::Element { tag, .. } => Some(tag),
            _ => None,
        }
    }

    /// The value of an attribute, for elements.
    pub fn attr(&self, name: &str) -> Option<&str> {
        match &self.kind {
            NodeKind::Element { attrs, .. } => attrs
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.as_str()),
            _ => None,
        }
    }

    /// All text under this node, in order.
    pub fn text_content(&self) -> String {
        match &self.kind {
            NodeKind::Text(text) => text.clone(),
            _ => self.children.iter().map(Node::text_content).collect(),
        }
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

    #[test]
    fn reads_attributes_and_text() {
        let mut p = Node::new(NodeKind::Element {
            tag: "p".to_string(),
            attrs: vec![("class".to_string(), "note".to_string())],
        });
        p.append(Node::text("a"));
        p.append(Node::text("b"));
        assert_eq!(p.tag(), Some("p"));
        assert_eq!(p.attr("class"), Some("note"));
        assert_eq!(p.attr("id"), None);
        assert_eq!(p.text_content(), "ab");
    }
}
