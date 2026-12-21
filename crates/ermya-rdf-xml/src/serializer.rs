use crate::{
    Error, Limits, names,
    xml::{XML, XMLNS},
};
use oxrdf::{NamedNode, NamedOrBlankNode, Term, Triple};
use std::collections::HashMap;

const RDF: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";

/// Serialize a graph using explicit rdf:Description elements.
///
/// # Errors
/// Returns an error when a resource limit is exceeded, a predicate cannot be
/// represented as an RDF/XML property QName, or a value contains a character
/// forbidden by XML 1.0. No partial output is returned.
pub fn serialize(triples: &[Triple], limits: Limits) -> Result<String, Error> {
    if triples.len() > limits.max_triples {
        return Err(Error::new("triple limit exceeded"));
    }
    if limits.max_depth < if triples.is_empty() { 1 } else { 3 } {
        return Err(Error::new("output XML depth limit exceeded"));
    }
    let mut output = Output {
        text: String::new(),
        limit: limits.max_bytes,
    };
    output.push("<rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n")?;
    let mut blanks = HashMap::new();
    for triple in triples {
        output.push("<rdf:Description ")?;
        match &triple.subject {
            NamedOrBlankNode::NamedNode(node) => output.attribute("rdf:about", node.as_str())?,
            NamedOrBlankNode::BlankNode(node) => {
                output.attribute("rdf:nodeID", &blank_name(&mut blanks, node.as_str()))?
            }
        }
        output.push("><p:")?;
        let predicate = triple.predicate.as_str();
        if let Some(local) = predicate.strip_prefix(RDF) {
            if matches!(
                local,
                "RDF"
                    | "ID"
                    | "about"
                    | "parseType"
                    | "resource"
                    | "nodeID"
                    | "datatype"
                    | "Description"
                    | "li"
                    | "aboutEach"
                    | "aboutEachPrefix"
                    | "bagID"
            ) {
                return Err(Error::new("predicate is reserved RDF/XML syntax"));
            }
        }
        let boundary = predicate
            .char_indices()
            .rev()
            .find(|(_, c)| !names::continuation(*c))
            .map_or(0, |(position, c)| position + c.len_utf8());
        let local_start = predicate[boundary..]
            .char_indices()
            .find(|(position, c)| {
                let namespace = &predicate[..boundary + position];
                names::start(*c)
                    && !matches!(namespace, XML | XMLNS)
                    && NamedNode::new(namespace).is_ok()
            })
            .map(|(position, _)| boundary + position)
            .ok_or_else(|| Error::new("predicate has no XML QName decomposition"))?;
        let (namespace, local) = predicate.split_at(local_start);
        if namespace.is_empty() || !names::ncname(local) {
            return Err(Error::new("predicate has no XML QName decomposition"));
        }
        output.push(local)?;
        output.push(" ")?;
        output.attribute("xmlns:p", namespace)?;
        match &triple.object {
            Term::NamedNode(node) => {
                output.push(" ")?;
                output.attribute("rdf:resource", node.as_str())?;
                output.push("/>")?;
            }
            Term::BlankNode(node) => {
                output.push(" ")?;
                output.attribute("rdf:nodeID", &blank_name(&mut blanks, node.as_str()))?;
                output.push("/>")?;
            }
            Term::Literal(literal) => {
                output.push(" ")?;
                if let Some(language) = literal.language() {
                    output.attribute("xml:lang", language)?;
                } else {
                    output.attribute("rdf:datatype", literal.datatype().as_str())?;
                }
                output.push(">")?;
                output.escaped(literal.value())?;
                output.push("</p:")?;
                output.push(local)?;
                output.push(">")?;
            }
        }
        output.push("</rdf:Description>\n")?;
    }
    output.push("</rdf:RDF>")?;
    Ok(output.text)
}

fn blank_name(names: &mut HashMap<String, String>, label: &str) -> String {
    let next = names.len();
    names
        .entry(label.to_owned())
        .or_insert_with(|| format!("b{next}"))
        .clone()
}

pub(crate) struct Output {
    text: String,
    limit: usize,
}
impl Output {
    pub(crate) fn new(limit: usize) -> Self {
        Self {
            text: String::new(),
            limit,
        }
    }
    pub(crate) fn finish(self) -> String {
        self.text
    }
    pub(crate) fn push(&mut self, value: &str) -> Result<(), Error> {
        if value.len() > self.limit.saturating_sub(self.text.len()) {
            return Err(Error::new("output byte limit exceeded"));
        }
        self.text.push_str(value);
        Ok(())
    }
    pub(crate) fn escaped(&mut self, value: &str) -> Result<(), Error> {
        for c in value.chars() {
            match c {
                '&' => self.push("&amp;")?,
                '<' => self.push("&lt;")?,
                '>' => self.push("&gt;")?,
                '"' => self.push("&quot;")?,
                '\t' => self.push("&#x9;")?,
                '\n' => self.push("&#xA;")?,
                '\r' => self.push("&#xD;")?,
                c if names::xml_char(c) => {
                    self.push(c.encode_utf8(&mut [0; 4]))?;
                }
                _ => return Err(Error::new("character cannot be represented in XML 1.0")),
            }
        }
        Ok(())
    }
    pub(crate) fn attribute(&mut self, name: &str, value: &str) -> Result<(), Error> {
        self.push(name)?;
        self.push("=\"")?;
        self.escaped(value)?;
        self.push("\"")
    }
}
