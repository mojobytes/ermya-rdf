use crate::{
    Error,
    serializer::Output,
    xml::{self, Content, Namespaces, XML},
};

// Exclusive namespace rendering with comments for parseType Literal only.
// Explicit rdf:datatype XMLLiteral lexical values never pass through here.
pub(crate) fn render(
    children: &[Content],
    namespaces: &Namespaces,
    max_bytes: usize,
) -> Result<String, Error> {
    let mut output = Output::new(max_bytes);
    content(children, namespaces, &Namespaces::new(), &mut output)?;
    Ok(output.finish())
}
fn content(
    children: &[Content],
    namespaces: &Namespaces,
    rendered: &Namespaces,
    output: &mut Output,
) -> Result<(), Error> {
    for child in children {
        match child {
            Content::Text(value) => {
                for c in value.chars() {
                    match c {
                        '&' => output.push("&amp;")?,
                        '<' => output.push("&lt;")?,
                        '>' => output.push("&gt;")?,
                        '\r' => output.push("&#xD;")?,
                        c => output.push(c.encode_utf8(&mut [0; 4]))?,
                    }
                }
            }
            Content::Comment(value) => {
                output.push("<!--")?;
                output.push(value)?;
                output.push("-->")?;
            }
            Content::Pi(value) => {
                output.push("<?")?;
                output.push(value)?;
                output.push("?>")?;
            }
            Content::Element(node) => {
                let ns = xml::namespaces(node, namespaces)?;
                let mut visible = Namespaces::new();
                let prefix = node.name.split_once(':').map_or("", |(p, _)| p);
                visible.insert(prefix.into(), ns.get(prefix).cloned().unwrap_or_default());
                let mut attrs = Vec::new();
                for (name, value) in &node.attrs {
                    if name == "xmlns" || name.starts_with("xmlns:") {
                        continue;
                    }
                    let expanded = xml::expanded(name, &ns, true)?;
                    if let Some((prefix, _)) = name.split_once(':') {
                        if expanded.0 != XML {
                            visible.insert(prefix.into(), expanded.0.clone());
                        }
                    }
                    attrs.push((expanded, name, value));
                }
                attrs.sort_by(|a, b| a.0.cmp(&b.0));
                let mut next = rendered.clone();
                output.push("<")?;
                output.push(&node.name)?;
                for (prefix, uri) in visible {
                    if prefix == "xml" || next.get(&prefix).map_or("", String::as_str) == uri {
                        continue;
                    }
                    output.push(" ")?;
                    output.attribute(
                        &if prefix.is_empty() {
                            "xmlns".into()
                        } else {
                            format!("xmlns:{prefix}")
                        },
                        &uri,
                    )?;
                    next.insert(prefix, uri);
                }
                for (_, name, value) in attrs {
                    output.push(" ")?;
                    output.attribute(name, value)?;
                }
                output.push(">")?;
                content(&node.children, &ns, &next, output)?;
                output.push("</")?;
                output.push(&node.name)?;
                output.push(">")?;
            }
        }
    }
    Ok(())
}
