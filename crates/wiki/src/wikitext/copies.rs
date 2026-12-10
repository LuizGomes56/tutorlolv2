//! Fields that an ability page copies from another one with `Template:Pst2`, as
//! Jayce's second Hextech Capacitor page: `skill = {{Data Jayce/Hextech Capacitor|pst2|skill}}`.
//!
//! `{{Data <Champion>/<Ability>|pst2|<field>}}` transcludes the data page of the
//! ability with `pst2` as its template, which returns that page's `<field>`. These
//! are resolved against the pages of the same champion before they are parsed

use {
    super::{Arg, Node, Nodes, Template},
    std::collections::BTreeMap,
};

const ABILITY_DATA: &str = "Ability data";
const SELECTOR: &str = "pst2";

/// Named fields of each `Ability data` page, by the ability's name
pub struct Copies(BTreeMap<String, Template>);

impl Copies {
    /// Reads the `Ability data` template of each page in `sources`
    pub fn new<'a>(sources: impl IntoIterator<Item = &'a str>) -> Self {
        let pages = sources
            .into_iter()
            .filter_map(|src| {
                let nodes = Nodes::parse(src);
                let data = nodes
                    .templates()
                    .into_iter()
                    .find(|template| template.name == ABILITY_DATA)?
                    .clone();

                let name = data.positional(0)?.plain().trim().to_string();

                Some((name, data))
            })
            .collect();

        Self(pages)
    }

    /// `src` with its copied fields replaced by their source, or `None` if it copies
    /// nothing. A field copied from a page that copies it too is resolved as well
    pub fn resolve(&self, src: &str) -> Option<String> {
        if !src.contains(SELECTOR) {
            return None;
        }

        let mut nodes = Nodes::parse(src);

        // A chain of copies is short; the bound only guards against cycles
        for _ in 0..4 {
            let resolved = self.expand(&nodes);

            if resolved == nodes {
                break;
            }

            nodes = resolved;
        }

        Some(nodes.to_string())
    }

    fn expand(&self, nodes: &Nodes) -> Nodes {
        Nodes(
            nodes
                .0
                .iter()
                .flat_map(|node| match node {
                    Node::Text(_) => vec![node.clone()],
                    Node::Template(template) => match self.copied(template) {
                        Some(value) => value.0.clone(),
                        None => vec![Node::Template(Template {
                            name: template.name.clone(),
                            args: template
                                .args
                                .iter()
                                .map(|arg| Arg {
                                    name: arg.name.clone(),
                                    value: self.expand(&arg.value),
                                })
                                .collect(),
                        })],
                    },
                })
                .collect(),
        )
    }

    /// Value of the field that `template` copies, if it is a `pst2` copy of a known page
    fn copied(&self, template: &Template) -> Option<&Nodes> {
        let (_, ability) = template.name.strip_prefix("Data ")?.split_once('/')?;
        let text = |index| Some(template.positional(index)?.plain().trim().to_string());

        if text(0)? != SELECTOR {
            return None;
        }

        self.0.get(ability.trim())?.named(&text(1)?)
    }
}
