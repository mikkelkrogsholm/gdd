//! Evaluate only the element steps, identifiers and positions in the bundled
//! FORMEX selectors. A project-supplied XPath is never executed.
use roxmltree::{Document, Node, ParsingOptions};
use std::io;

pub(super) fn parse(xml: &str) -> io::Result<Document<'_>> {
    Document::parse_with_options(
        xml,
        ParsingOptions {
            allow_dtd: false,
            nodes_limit: 150_000,
            entity_resolver: None,
        },
    )
    .map_err(io::Error::other)
}

pub(super) fn identity(root: Node<'_, '_>, act: &str) -> io::Result<String> {
    let mut headers = root.children().filter(|n| n.has_tag_name("INFO.CONSLEG"));
    if !root.has_tag_name("CONS.ACT") || headers.clone().count() != 1 {
        return Err(io::Error::other(
            "Expected one FORMEX consolidation header.",
        ));
    }
    let header = headers.next().unwrap();
    let date = header.attribute("START.DATE").unwrap_or_default();
    if header.attribute("CONSLEG.REF") != Some(act) || !valid_date(date) {
        return Err(io::Error::other(
            "Wrong legal act or invalid consolidation date.",
        ));
    }
    Ok(format!("0{act}-{date}"))
}

pub(super) fn valid_date(date: &str) -> bool {
    if date.len() != 8 || !date.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let Ok(month) = time::Month::try_from(date[4..6].parse::<u8>().unwrap()) else {
        return false;
    };
    time::Date::from_calendar_date(
        date[..4].parse().unwrap(),
        month,
        date[6..].parse().unwrap(),
    )
    .is_ok()
}

pub(super) fn select<'a>(root: Node<'a, 'a>, path: &str) -> Option<Node<'a, 'a>> {
    let (mut current, rest) = if let Some(article) = path.strip_prefix(".//ARTICLE[@IDENTIFIER='") {
        let (id, rest) = article.split_once("']")?;
        let mut matches = root
            .descendants()
            .filter(|n| n.has_tag_name("ARTICLE") && n.attribute("IDENTIFIER") == Some(id));
        let first = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
        if rest.is_empty() {
            return Some(first);
        }
        (vec![first], rest.strip_prefix('/')?)
    } else {
        (vec![root], path.strip_prefix("./")?)
    };
    for step in rest.split('/') {
        let (tag, predicate) = match step.split_once('[') {
            Some((tag, p)) => (tag, Some(p.strip_suffix(']')?)),
            None => (step, None),
        };
        let mut next = Vec::new();
        for parent in current {
            let mut elements = parent.children().filter(|n| n.has_tag_name(tag));
            match predicate {
                Some(p) if p.starts_with("@IDENTIFIER='") => {
                    let value = p.strip_prefix("@IDENTIFIER='")?.strip_suffix('\'')?;
                    next.extend(elements.filter(|e| e.attribute("IDENTIFIER") == Some(value)));
                }
                Some(n) => next.extend(elements.nth(n.parse::<usize>().ok()?.checked_sub(1)?)),
                None => next.extend(elements),
            }
        }
        current = next;
    }
    match current.as_slice() {
        [one] => Some(*one),
        _ => None,
    }
}

/// Keep inline punctuation and words intact. Separate FORMEX headings, list
/// labels and paragraphs, which often have no intervening XML whitespace.
pub(super) fn text(node: Node<'_, '_>) -> String {
    let mut out = String::new();
    for n in node.descendants() {
        if n.is_text() {
            out.push_str(n.text().unwrap_or_default());
            continue;
        }
        match n.tag_name().name() {
            "ALINEA" | "P" | "TXT"
                if n.prev_sibling_element()
                    .is_some_and(|p| matches!(p.tag_name().name(), "NO.PARAG" | "NO.P")) =>
            {
                out.push(' ')
            }
            "P" if n.prev_sibling_element().is_none()
                && n.parent_element().is_some_and(|p| p.has_tag_name("ALINEA")) => {}
            "QUOT.START" | "QUOT.END" => {
                if let Some(c) = n
                    .attribute("CODE")
                    .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                    .and_then(char::from_u32)
                    .filter(|c| !c.is_control())
                {
                    out.push(c);
                }
            }
            "CELL" => out.push(' '),
            "ALINEA" | "TI.ART" | "STI.ART" | "TI" | "P" | "PARAG" | "ITEM" | "ROW" => {
                out.push('\n')
            }
            _ => {}
        }
    }
    out.lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_exact_elements_and_keep_list_markers_and_inline_text() {
        let xml = r#"<CONS.ACT><CONS.DOC><ARTICLE IDENTIFIER="014"><PARAG IDENTIFIER="014.002"><NO.PARAG>2.</NO.PARAG><ALINEA><P>Review <HT>both</HT>:</P><LIST><ITEM><NP><NO.P>(a)</NO.P><TXT>input &amp; output</TXT></NP></ITEM><ITEM><NP><NO.P>(b)</NO.P><TXT>context.</TXT></NP></ITEM></LIST></ALINEA></PARAG></ARTICLE><CONS.ANNEX/><CONS.ANNEX>Two</CONS.ANNEX></CONS.DOC></CONS.ACT>"#;
        let doc = parse(xml).unwrap();
        let root = doc.root_element();
        let article = ".//ARTICLE[@IDENTIFIER='014']/PARAG[@IDENTIFIER='014.002']";
        assert_eq!(
            text(select(root, article).unwrap()),
            "2. Review both:\n(a) input & output\n(b) context."
        );
        let path = format!("{article}/ALINEA/LIST/ITEM[2]/NP");
        let selected = select(root, &path).unwrap();
        assert_eq!(
            &xml[selected.range()],
            "<NP><NO.P>(b)</NO.P><TXT>context.</TXT></NP>"
        );
        assert_eq!(
            text(select(root, "./CONS.DOC/CONS.ANNEX[2]").unwrap()),
            "Two"
        );
        for invalid in [
            "./CONS.DOC/CONS.ANNEX",
            "./CONS.DOC/CONS.ANNEX[0]",
            "./CONS.DOC/CONS.ANNEX[3]",
            "//ARTICLE",
            "./*",
        ] {
            assert!(select(root, invalid).is_none());
        }
    }

    #[test]
    fn reject_ambiguous_identifiers_and_entity_declarations() {
        let doc =
            parse("<CONS.ACT><ARTICLE IDENTIFIER='001'/><ARTICLE IDENTIFIER='001'/></CONS.ACT>")
                .unwrap();
        assert!(select(doc.root_element(), ".//ARTICLE[@IDENTIFIER='001']").is_none());
        assert!(parse("<!DOCTYPE x [<!ENTITY e 'expanded'>]><x>&e;</x>").is_err());
    }
}
