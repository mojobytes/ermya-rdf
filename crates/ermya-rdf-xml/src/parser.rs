use crate::{
    Error, Limits, iri, names,
    xml::{self, Content, Element, Namespaces, XML},
    xml_literal,
};
use oxrdf::{BlankNode, Literal, NamedNode, NamedOrBlankNode, Term, Triple};
use std::collections::{BTreeMap, HashMap, HashSet};
const RDF: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";

#[derive(Clone, Default)]
struct Context {
    namespaces: Namespaces,
    base: Option<String>,
    language: Option<String>,
}
impl Context {
    fn scope(&self, node: &Element) -> Result<Self, Error> {
        let mut next = self.clone();
        next.namespaces = xml::namespaces(node, &self.namespaces)?;
        for (name, value) in &node.attrs {
            if name == "xmlns" || name.starts_with("xmlns:") {
                continue;
            }
            let (uri, local) = xml::expanded(name, &next.namespaces, true)?;
            if uri == XML && local == "base" {
                next.base = Some(iri::resolve(value, self.base.as_deref())?);
            }
            if uri == XML && local == "lang" {
                next.language = if value.is_empty() {
                    None
                } else {
                    Literal::new_language_tagged_literal("", value)
                        .map_err(|e| Error::new(e.to_string()))?;
                    Some(value.to_ascii_lowercase())
                };
            }
        }
        Ok(next)
    }
    fn iri(&self, value: &str) -> Result<NamedNode, Error> {
        NamedNode::new(iri::resolve(value, self.base.as_deref())?)
            .map_err(|e| Error::new(e.to_string()))
    }
    fn name(&self, value: &str, attribute: bool) -> Result<String, Error> {
        let (namespace, local) = xml::expanded(value, &self.namespaces, attribute)?;
        if namespace.is_empty() {
            return Err(Error::new("RDF names require a namespace"));
        }
        Ok(format!("{namespace}{local}"))
    }
    fn literal(&self, value: String) -> Result<Literal, Error> {
        match &self.language {
            Some(lang) => Literal::new_language_tagged_literal(value, lang)
                .map_err(|e| Error::new(e.to_string())),
            None => Ok(Literal::new_simple_literal(value)),
        }
    }
}

/// Parse one UTF-8 RDF/XML graph without storage, network access or partial results.
///
/// # Errors
/// Rejects malformed XML/RDF, invalid IRIs, DTDs, duplicate rdf:ID values and
/// documents exceeding the supplied limits. An external base must be absolute.
/// The result contains all emitted triples or an error; blank labels are scoped
/// to this parse invocation. XMLLiteral parseType content uses exclusive
/// namespace rendering with comments; explicitly typed literals are preserved.
pub fn parse(input: &str, base_iri: Option<&str>, limits: Limits) -> Result<Vec<Triple>, Error> {
    parse_with_guard(input, base_iri, limits, |_| Ok(()))
}

/// Parse RDF/XML with a caller check before retaining each emitted triple.
///
/// The callback sees triples in emission order, including duplicates. Property
/// attributes on a node are emitted in expanded-name order.
///
/// # Errors
/// Returns the same errors as [`parse`], or the callback's diagnostic if it
/// rejects a triple. Rejection stops emission and returns no partial graph.
pub fn parse_with_guard(
    input: &str,
    base_iri: Option<&str>,
    limits: Limits,
    guard: impl FnMut(&Triple) -> Result<(), String>,
) -> Result<Vec<Triple>, Error> {
    if let Some(base) = base_iri {
        NamedNode::new(base).map_err(|e| Error::new(e.to_string()))?;
    }
    if input.len() > limits.max_bytes {
        return Err(Error::new("input byte limit exceeded"));
    }
    let normalized = if input.contains('\r') {
        std::borrow::Cow::Owned(input.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        std::borrow::Cow::Borrowed(input)
    };
    let root = xml::document(&normalized, limits)?;
    let mut parser = Parser {
        input: &normalized,
        limits,
        triples: Vec::new(),
        ids: HashSet::new(),
        labels: HashMap::new(),
        guard,
    };
    let context = Context {
        base: base_iri.map(str::to_owned),
        ..Context::default()
    };
    let scoped = context
        .scope(&root)
        .map_err(|e| xml::at(e, &normalized, root.offset))?;
    if scoped.name(&root.name, false)? == format!("{RDF}RDF") {
        if !attributes(&root, &scoped)?.is_empty() {
            return Err(Error::new("rdf:RDF cannot have RDF attributes"));
        }
        for child in elements(&root)? {
            parser.node(child, &scoped)?;
        }
    } else {
        parser.node(&root, &context)?;
    }
    Ok(parser.triples)
}
struct Parser<'a, G> {
    input: &'a str,
    limits: Limits,
    triples: Vec<Triple>,
    ids: HashSet<String>,
    labels: HashMap<String, BlankNode>,
    guard: G,
}
impl<G: FnMut(&Triple) -> Result<(), String>> Parser<'_, G> {
    fn emit(
        &mut self,
        subject: NamedOrBlankNode,
        predicate: String,
        object: Term,
    ) -> Result<(), Error> {
        if self.triples.len() >= self.limits.max_triples {
            return Err(Error::new("triple limit exceeded"));
        }
        let predicate = NamedNode::new(predicate).map_err(|e| Error::new(e.to_string()))?;
        let triple = Triple::new(subject, predicate, object);
        (self.guard)(&triple).map_err(Error::new)?;
        self.triples.push(triple);
        Ok(())
    }
    fn id(&mut self, value: &str, context: &Context) -> Result<NamedNode, Error> {
        if !names::ncname(value) {
            return Err(Error::new("rdf:ID must be an XML NCName"));
        }
        let iri = context.iri(&format!("#{value}"))?;
        if !self.ids.insert(iri.as_str().into()) {
            return Err(Error::new("duplicate rdf:ID"));
        }
        Ok(iri)
    }
    fn blank(&mut self, label: Option<&str>) -> Result<BlankNode, Error> {
        if let Some(label) = label {
            if !names::ncname(label) {
                return Err(Error::new("rdf:nodeID must be an XML NCName"));
            }
            Ok(self.labels.entry(label.into()).or_default().clone())
        } else {
            Ok(BlankNode::default())
        }
    }
    fn node(&mut self, node: &Element, parent: &Context) -> Result<NamedOrBlankNode, Error> {
        self.node_inner(node, parent)
            .map_err(|e| xml::at(e, self.input, node.offset))
    }
    fn node_inner(&mut self, node: &Element, parent: &Context) -> Result<NamedOrBlankNode, Error> {
        let context = parent.scope(node)?;
        let name = context.name(&node.name, false)?;
        if forbidden(&name) || name == format!("{RDF}li") {
            return Err(Error::new("reserved RDF node element"));
        }
        let mut attrs = attributes(node, &context)?;
        let about = attrs.remove(&format!("{RDF}about"));
        let id = attrs.remove(&format!("{RDF}ID"));
        let label = attrs.remove(&format!("{RDF}nodeID"));
        if [about.is_some(), id.is_some(), label.is_some()]
            .into_iter()
            .filter(|v| *v)
            .count()
            > 1
        {
            return Err(Error::new("conflicting RDF subject attributes"));
        }
        let subject: NamedOrBlankNode = if let Some(about) = about {
            context.iri(&about)?.into()
        } else if let Some(id) = id {
            self.id(&id, &context)?.into()
        } else {
            self.blank(label.as_deref())?.into()
        };
        if name != format!("{RDF}Description") {
            self.emit(
                subject.clone(),
                format!("{RDF}type"),
                NamedNode::new(name)
                    .map_err(|e| Error::new(e.to_string()))?
                    .into(),
            )?;
        }
        self.property_attributes(&subject, &attrs, &context)?;
        self.properties(&subject, node, &context)?;
        Ok(subject)
    }
    fn property_attributes(
        &mut self,
        subject: &NamedOrBlankNode,
        attrs: &BTreeMap<String, String>,
        context: &Context,
    ) -> Result<(), Error> {
        for (name, value) in attrs {
            if forbidden(name)
                || name == &format!("{RDF}Description")
                || name == &format!("{RDF}li")
            {
                return Err(Error::new("reserved RDF property attribute"));
            }
            let object = if name == &format!("{RDF}type") {
                context.iri(value)?.into()
            } else {
                context.literal(value.clone())?.into()
            };
            self.emit(subject.clone(), name.clone(), object)?;
        }
        Ok(())
    }
    fn properties(
        &mut self,
        subject: &NamedOrBlankNode,
        parent: &Element,
        context: &Context,
    ) -> Result<(), Error> {
        let mut ordinal = 0;
        for node in elements(parent)? {
            self.property(subject, node, context, &mut ordinal)
                .map_err(|e| xml::at(e, self.input, node.offset))?;
        }
        Ok(())
    }
    fn property(
        &mut self,
        subject: &NamedOrBlankNode,
        node: &Element,
        parent: &Context,
        ordinal: &mut usize,
    ) -> Result<(), Error> {
        let context = parent.scope(node)?;
        let mut predicate = context.name(&node.name, false)?;
        if forbidden(&predicate) || predicate == format!("{RDF}Description") {
            return Err(Error::new("reserved RDF property element"));
        }
        if predicate == format!("{RDF}li") {
            *ordinal += 1;
            predicate = format!("{RDF}_{ordinal}");
        }
        let mut attrs = attributes(node, &context)?;
        let id = attrs
            .remove(&format!("{RDF}ID"))
            .map(|id| self.id(&id, &context))
            .transpose()?;
        let object = if let Some(kind) = attrs.remove(&format!("{RDF}parseType")) {
            if !attrs.is_empty() {
                return Err(Error::new("parseType conflicts with other RDF attributes"));
            }
            match kind.as_str() {
                "Resource" => {
                    let blank: NamedOrBlankNode = self.blank(None)?.into();
                    self.properties(&blank, node, &context)?;
                    Term::from(blank)
                }
                "Collection" => self.collection(node, &context)?,
                _ => Literal::new_typed_literal(
                    xml_literal::render(
                        &node.children,
                        &context.namespaces,
                        self.limits.max_bytes,
                    )?,
                    NamedNode::new(format!("{RDF}XMLLiteral")).unwrap(),
                )
                .into(),
            }
        } else {
            let resource = attrs.remove(&format!("{RDF}resource"));
            let label = attrs.remove(&format!("{RDF}nodeID"));
            let datatype = attrs.remove(&format!("{RDF}datatype"));
            let nodes: Vec<_> = node
                .children
                .iter()
                .filter_map(|child| {
                    if let Content::Element(node) = child {
                        Some(node)
                    } else {
                        None
                    }
                })
                .collect();
            let text: String = node
                .children
                .iter()
                .filter_map(|child| {
                    if let Content::Text(text) = child {
                        Some(text.as_str())
                    } else {
                        None
                    }
                })
                .collect();
            if resource.is_some() && label.is_some() {
                return Err(Error::new("resource and nodeID conflict"));
            }
            if let Some(datatype) = datatype {
                if resource.is_some() || label.is_some() || !attrs.is_empty() || !nodes.is_empty() {
                    return Err(Error::new("datatype conflicts with property content"));
                }
                Literal::new_typed_literal(text, context.iri(&datatype)?).into()
            } else if resource.is_some() || label.is_some() || !attrs.is_empty() {
                if !nodes.is_empty() || !text.is_empty() {
                    return Err(Error::new("empty property has content"));
                }
                let object: NamedOrBlankNode = if let Some(resource) = resource {
                    context.iri(&resource)?.into()
                } else {
                    self.blank(label.as_deref())?.into()
                };
                self.property_attributes(&object, &attrs, &context)?;
                Term::from(object)
            } else if !nodes.is_empty() {
                if nodes.len() != 1 || !xml::whitespace(&text) {
                    return Err(Error::new(
                        "resource property requires one node and whitespace",
                    ));
                }
                Term::from(self.node(nodes[0], &context)?)
            } else {
                context.literal(text)?.into()
            }
        };
        self.emit(subject.clone(), predicate.clone(), object.clone())?;
        if let Some(id) = id {
            let id: NamedOrBlankNode = id.into();
            self.emit(
                id.clone(),
                format!("{RDF}type"),
                NamedNode::new(format!("{RDF}Statement")).unwrap().into(),
            )?;
            self.emit(
                id.clone(),
                format!("{RDF}subject"),
                Term::from(subject.clone()),
            )?;
            self.emit(
                id.clone(),
                format!("{RDF}predicate"),
                NamedNode::new(predicate)
                    .map_err(|e| Error::new(e.to_string()))?
                    .into(),
            )?;
            self.emit(id, format!("{RDF}object"), object)?;
        }
        Ok(())
    }
    fn collection(&mut self, node: &Element, context: &Context) -> Result<Term, Error> {
        let items = elements(node)?;
        if items.is_empty() {
            return Ok(NamedNode::new(format!("{RDF}nil")).unwrap().into());
        }
        let head = self.blank(None)?;
        let mut current = head.clone();
        for (i, node) in items.iter().enumerate() {
            let item = self.node(node, context)?;
            self.emit(
                current.clone().into(),
                format!("{RDF}first"),
                Term::from(item),
            )?;
            let next: Term = if i + 1 == items.len() {
                NamedNode::new(format!("{RDF}nil")).unwrap().into()
            } else {
                self.blank(None)?.into()
            };
            self.emit(current.clone().into(), format!("{RDF}rest"), next.clone())?;
            if let Term::BlankNode(next) = next {
                current = next;
            }
        }
        Ok(head.into())
    }
}
fn attributes(node: &Element, context: &Context) -> Result<BTreeMap<String, String>, Error> {
    let mut result = BTreeMap::new();
    for (name, value) in &node.attrs {
        // RDF/XML reserves names whose prefix, or unprefixed local name, starts with "xml".
        if name
            .get(..3)
            .is_some_and(|start| start.eq_ignore_ascii_case("xml"))
        {
            continue;
        }
        result.insert(context.name(name, true)?, value.clone());
    }
    Ok(result)
}
fn elements(node: &Element) -> Result<Vec<&Element>, Error> {
    let mut result = Vec::new();
    for child in &node.children {
        match child {
            Content::Element(node) => result.push(node),
            Content::Text(text) if !xml::whitespace(text) => {
                return Err(Error::new("unexpected text in RDF node content"));
            }
            _ => {}
        }
    }
    Ok(result)
}
fn forbidden(name: &str) -> bool {
    name.strip_prefix(RDF).is_some_and(|local| {
        matches!(
            local,
            "RDF"
                | "ID"
                | "about"
                | "parseType"
                | "resource"
                | "nodeID"
                | "datatype"
                | "aboutEach"
                | "aboutEachPrefix"
                | "bagID"
        )
    })
}
