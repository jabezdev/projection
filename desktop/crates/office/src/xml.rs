use roxmltree::{Document, Node};

pub fn parse(text: &str) -> anyhow::Result<Document<'_>> {
    let options = roxmltree::ParsingOptions { allow_dtd: false, nodes_limit: 4_000_000 };
    Document::parse_with_options(text, options).map_err(|e| anyhow::anyhow!("The file holds broken XML: {e}"))
}

pub fn named<'a, 'input>(node: Node<'a, 'input>, name: &'a str) -> impl Iterator<Item = Node<'a, 'input>> {
    node.children().filter(move |child| child.is_element() && child.tag_name().name() == name)
}

pub fn child<'a, 'input>(node: Node<'a, 'input>, name: &'a str) -> Option<Node<'a, 'input>> {
    named(node, name).next()
}

pub fn descendants<'a, 'input>(node: Node<'a, 'input>, name: &'a str) -> impl Iterator<Item = Node<'a, 'input>> {
    node.descendants().filter(move |n| n.is_element() && n.tag_name().name() == name)
}

pub fn attribute<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    node.attributes().find(|a| a.name() == name).map(|a| a.value())
}

pub fn clean(text: &str) -> String {
    text.lines().map(str::trim_end).collect::<Vec<_>>().join("\n").trim().to_string()
}
