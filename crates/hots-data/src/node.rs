//! An XML element of the game's data, owned, as much of it as lookups read.

/// How deep elements may nest: the game's data goes a handful of levels deep; this keeps
/// a hostile file from exhausting the stack.
const MAX_DEPTH: usize = 128;

/// An element: its name, attributes and child elements (text and comments dropped).
#[derive(Debug, Clone)]
pub(crate) struct Node {
    name: Box<str>,
    attributes: Box<[Attribute]>,
    children: Box<[Node]>,
}

#[derive(Debug, Clone)]
struct Attribute {
    name: Box<str>,
    value: Box<str>,
}

/// The element nests deeper than [`MAX_DEPTH`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TooDeep;

impl Node {
    pub(crate) fn from_xml(element: roxmltree::Node<'_, '_>) -> Result<Self, TooDeep> {
        Self::at_depth(element, 0)
    }

    fn at_depth(element: roxmltree::Node<'_, '_>, depth: usize) -> Result<Self, TooDeep> {
        if depth > MAX_DEPTH {
            return Err(TooDeep);
        }
        Ok(Self {
            name: element.tag_name().name().into(),
            attributes: element
                .attributes()
                .map(|attribute| Attribute {
                    name: attribute.name().into(),
                    value: attribute.value().into(),
                })
                .collect(),
            children: element
                .children()
                .filter(roxmltree::Node::is_element)
                .map(|child| Self::at_depth(child, depth + 1))
                .collect::<Result<_, _>>()?,
        })
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// An attribute's value; the data is not consistent about case (`value`, `Value`).
    pub(crate) fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|attribute| attribute.name.eq_ignore_ascii_case(name))
            .map(|attribute| &*attribute.value)
    }

    /// The child elements called `name`, whatever its case.
    pub(crate) fn children_named<'a, 'n>(
        &'a self,
        name: &'n str,
    ) -> impl Iterator<Item = &'a Node> + Clone + use<'a, 'n> {
        self.children
            .iter()
            .filter(move |child| child.name.eq_ignore_ascii_case(name))
    }
}
