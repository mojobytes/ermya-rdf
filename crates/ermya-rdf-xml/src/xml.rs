use crate::{Error, Limits, names};
use oxrdf::NamedNode;
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};
use std::collections::{BTreeMap, HashSet};

pub(crate) const XML: &str = "http://www.w3.org/XML/1998/namespace";
pub(crate) const XMLNS: &str = "http://www.w3.org/2000/xmlns/";
pub(crate) type Namespaces = BTreeMap<String, String>;
#[derive(Clone)]
pub(crate) struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Content>,
    pub offset: usize,
}
#[derive(Clone)]
pub(crate) enum Content {
    Element(Element),
    Text(String),
    Comment(String),
    Pi(String),
}

pub(crate) fn document(input: &str, limits: Limits) -> Result<Element, Error> {
    if input.len() > limits.max_bytes {
        return Err(Error::new("input byte limit exceeded"));
    }
    if !input.chars().all(names::xml_char) {
        return Err(Error::new("invalid XML 1.0 character"));
    }
    let mut reader = Reader::from_str(input);
    reader.config_mut().check_comments = true;
    let mut stack: Vec<Element> = Vec::new();
    let mut root = None;
    let mut declaration_allowed = true;
    let mut offset = 0;
    let result = (|| {
        loop {
            offset = reader.buffer_position() as usize;
            let event = reader
                .read_event()
                .map_err(|e| at(Error::new(e.to_string()), input, offset))?;
            let empty_event = matches!(event, Event::Empty(_));
            match event {
                Event::Start(ref event) | Event::Empty(ref event) => {
                    declaration_allowed = false;
                    if stack.len() >= limits.max_depth {
                        return Err(at(Error::new("XML depth limit exceeded"), input, offset));
                    }
                    let name = event.name().as_ref().to_owned();
                    attribute_separators(event.as_ref(), name.len())?;
                    let mut attrs = Vec::new();
                    for attr in event.attributes() {
                        let attr = attr.map_err(|e| Error::new(e.to_string()))?;
                        let key = attr.key.as_ref().to_owned();
                        if attr.value.contains('<') {
                            return Err(Error::new("raw < in XML attribute"));
                        }
                        let value = attr.value.replace(['\n', '\t'], " ");
                        let value = quick_xml::escape::unescape(&value)
                            .map_err(|e| Error::new(e.to_string()))?
                            .into_owned();
                        if !value.chars().all(names::xml_char) {
                            return Err(Error::new("invalid XML attribute character"));
                        }
                        attrs.push((key, value));
                    }
                    let node = Element {
                        name,
                        attrs,
                        children: Vec::new(),
                        offset,
                    };
                    if empty_event {
                        attach(node, &mut stack, &mut root)?;
                    } else {
                        stack.push(node);
                    }
                }
                Event::End(_) => {
                    let node = stack
                        .pop()
                        .ok_or_else(|| Error::new("unexpected closing element"))?;
                    attach(node, &mut stack, &mut root)?;
                }
                Event::Text(text) => {
                    declaration_allowed = false;
                    if text.as_ref().contains("]]>") {
                        return Err(Error::new("raw ]]> is forbidden in XML text"));
                    }
                    let value = text.as_ref().to_owned();
                    text_content(value, &mut stack)?;
                }
                Event::CData(text) => {
                    declaration_allowed = false;
                    if stack.is_empty() {
                        return Err(Error::new("CDATA outside document element"));
                    }
                    text_content(text.as_ref().to_owned(), &mut stack)?;
                }
                Event::GeneralRef(reference) => {
                    declaration_allowed = false;
                    if stack.is_empty() {
                        return Err(Error::new("entity reference outside document element"));
                    }
                    let raw = format!("&{};", reference.as_ref());
                    let value = quick_xml::escape::unescape(&raw)
                        .map_err(|e| Error::new(e.to_string()))?
                        .into_owned();
                    if !value.chars().all(names::xml_char) {
                        return Err(Error::new("invalid XML character reference"));
                    }
                    text_content(value, &mut stack)?;
                }
                Event::Comment(comment) => {
                    declaration_allowed = false;
                    if comment.ends_with('-') {
                        return Err(Error::new("invalid XML comment ending"));
                    }
                    if let Some(parent) = stack.last_mut() {
                        parent
                            .children
                            .push(Content::Comment(comment.as_ref().to_owned()));
                    }
                }
                Event::PI(pi) => {
                    declaration_allowed = false;
                    let value = pi.as_ref();
                    let target = value.split([' ', '\t', '\r', '\n']).next().unwrap_or("");
                    let mut chars = target.chars();
                    if !chars.next().is_some_and(|c| c == ':' || names::start(c))
                        || !chars.all(|c| c == ':' || names::continuation(c))
                        || target.eq_ignore_ascii_case("xml")
                    {
                        return Err(Error::new("invalid XML processing instruction target"));
                    }
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(Content::Pi(value.into()));
                    }
                }
                Event::Decl(decl) => {
                    if !declaration_allowed {
                        return Err(Error::new("misplaced XML declaration"));
                    }
                    declaration_allowed = false;
                    declaration(decl.as_ref())?;
                }
                Event::DocType(_) => return Err(Error::new("DTDs are not allowed")),
                Event::Eof => break,
            }
        }
        if !stack.is_empty() {
            return Err(Error::new("unclosed XML element"));
        }
        root.ok_or_else(|| Error::new("missing document element"))
    })();
    result.map_err(|error| at(error, input, offset))
}
// The tokenizer accepts adjacent attributes; XML requires S between them.
fn attribute_separators(value: &str, name_length: usize) -> Result<(), Error> {
    let bytes = value.as_bytes();
    let mut i = name_length;
    let space = |b: u8| matches!(b, b' ' | b'\t' | b'\r' | b'\n');
    while i < bytes.len() {
        if !space(bytes[i]) {
            return Err(Error::new("XML attributes require whitespace separators"));
        }
        while i < bytes.len() && space(bytes[i]) {
            i += 1;
        }
        if i == bytes.len() {
            break;
        }
        let start = i;
        while i < bytes.len() && !space(bytes[i]) && bytes[i] != b'=' {
            i += 1;
        }
        if i == start {
            return Err(Error::new("missing XML attribute name"));
        }
        while i < bytes.len() && space(bytes[i]) {
            i += 1;
        }
        if bytes.get(i) != Some(&b'=') {
            return Err(Error::new("missing XML attribute equals sign"));
        }
        i += 1;
        while i < bytes.len() && space(bytes[i]) {
            i += 1;
        }
        let quote = *bytes
            .get(i)
            .ok_or_else(|| Error::new("missing XML attribute value"))?;
        if !matches!(quote, b'\'' | b'"') {
            return Err(Error::new("unquoted XML attribute value"));
        }
        i += 1;
        while i < bytes.len() && bytes[i] != quote {
            i += 1;
        }
        if i == bytes.len() {
            return Err(Error::new("unclosed XML attribute value"));
        }
        i += 1;
    }
    Ok(())
}
fn declaration(value: &str) -> Result<(), Error> {
    attribute_separators(value, 3)
        .map_err(|error| Error::new(format!("invalid XML declaration: {error}")))?;
    let element = BytesStart::from_content(value, 3);
    let mut state = 0;
    for attr in element.attributes() {
        let attr = attr.map_err(|error| Error::new(format!("invalid XML declaration: {error}")))?;
        match (state, attr.key.as_ref(), attr.value.as_ref()) {
            (0, "version", "1.0") => state = 1,
            (1, "encoding", encoding) if encoding.eq_ignore_ascii_case("UTF-8") => state = 2,
            (1 | 2, "standalone", "yes" | "no") => state = 3,
            _ => {
                return Err(Error::new(
                    "invalid XML declaration pseudoattribute or order",
                ));
            }
        }
    }
    if state == 0 {
        return Err(Error::new("XML declaration requires version 1.0"));
    }
    Ok(())
}
fn attach(node: Element, stack: &mut [Element], root: &mut Option<Element>) -> Result<(), Error> {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(Content::Element(node));
    } else if root.replace(node).is_some() {
        return Err(Error::new("multiple document elements"));
    }
    Ok(())
}
fn text_content(value: String, stack: &mut [Element]) -> Result<(), Error> {
    if let Some(parent) = stack.last_mut() {
        if let Some(Content::Text(last)) = parent.children.last_mut() {
            last.push_str(&value);
        } else {
            parent.children.push(Content::Text(value));
        }
    } else if !whitespace(&value) {
        return Err(Error::new("text outside document element"));
    }
    Ok(())
}
pub(crate) fn whitespace(value: &str) -> bool {
    value.chars().all(|c| matches!(c, ' ' | '\t' | '\r' | '\n'))
}
pub(crate) fn at(mut error: Error, input: &str, offset: usize) -> Error {
    if error.line.is_none() {
        let prefix = &input[..offset.min(input.len())];
        error.line = Some(prefix.bytes().filter(|b| *b == b'\n').count() + 1);
        error.column = Some(prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1);
    }
    error
}
pub(crate) fn namespaces(node: &Element, parent: &Namespaces) -> Result<Namespaces, Error> {
    let mut result = parent.clone();
    result.insert("xml".into(), XML.into());
    for (name, value) in &node.attrs {
        if name == "xmlns" || name.starts_with("xmlns:") {
            let prefix = name.strip_prefix("xmlns:").unwrap_or("");
            if (name != "xmlns" && prefix.is_empty())
                || (!prefix.is_empty() && !names::ncname(prefix))
                || prefix == "xmlns"
                || value == XMLNS
                || (prefix == "xml") != (value == XML)
                || (!prefix.is_empty() && value.is_empty())
            {
                return Err(Error::new("invalid namespace declaration"));
            }
            if !value.is_empty() {
                NamedNode::new(value).map_err(|e| Error::new(e.to_string()))?;
            }
            result.insert(prefix.into(), value.clone());
        }
    }
    expanded(&node.name, &result, false)?;
    let mut seen = HashSet::new();
    for (name, _) in &node.attrs {
        if name == "xmlns" || name.starts_with("xmlns:") {
            continue;
        }
        if !seen.insert(expanded(name, &result, true)?) {
            return Err(Error::new("duplicate expanded attribute"));
        }
    }
    Ok(result)
}
pub(crate) fn expanded(
    name: &str,
    ns: &Namespaces,
    attribute: bool,
) -> Result<(String, String), Error> {
    let (prefix, local) = name.split_once(':').unwrap_or(("", name));
    if name.starts_with(':')
        || !names::ncname(local)
        || (!prefix.is_empty() && !names::ncname(prefix))
    {
        return Err(Error::new("invalid XML QName"));
    }
    let uri = if prefix.is_empty() {
        if attribute {
            ""
        } else {
            ns.get("").map_or("", String::as_str)
        }
    } else {
        ns.get(prefix)
            .ok_or_else(|| Error::new("undeclared XML prefix"))?
    };
    Ok((uri.into(), local.into()))
}
