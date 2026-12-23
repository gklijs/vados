//! What vados's Markdown adds to CommonMark: tables in GitHub's syntax, and
//! an `id` on every heading, spelled the way GitHub spells its anchors, so a
//! link to `/page#section` reaches it. See `vados.allium`'s
//! `MarkdownTablesAndHeadingIds`.

use pulldown_cmark::{CowStr, Event, Options, Parser, Tag, TagEnd};
use std::collections::HashMap;

/// The parser every Markdown reader in vados uses, so what `check` sees is
/// what `generate` renders.
pub(crate) fn parser(text: &str) -> Parser<'_> {
    Parser::new_ext(text, Options::ENABLE_TABLES)
}

/// Gives each heading without an id one from its text, unique within the
/// document (a repeat gets `-1`, `-2`, ... as on GitHub), and wraps each
/// table in a `<div class="vados-table">` that scrolls when it's wider than
/// the column.
pub(crate) fn extend<'a>(events: impl Iterator<Item = Event<'a>>) -> Vec<Event<'a>> {
    let mut events: Vec<Event<'a>> = events.collect();
    let mut used: HashMap<String, usize> = HashMap::new();
    let mut i = 0;
    while i < events.len() {
        if let Event::Start(Tag::Heading { id: None, .. }) = &events[i] {
            let text: String = events[i + 1..]
                .iter()
                .take_while(|e| !matches!(e, Event::End(TagEnd::Heading(_))))
                .filter_map(|e| match e {
                    Event::Text(t) | Event::Code(t) => Some(t.as_ref()),
                    _ => None,
                })
                .collect();
            let slug = unique(slug(&text), &mut used);
            if let Event::Start(Tag::Heading { id, .. }) = &mut events[i] {
                *id = Some(CowStr::from(slug));
            }
        }
        i += 1;
    }
    let mut extended = Vec::with_capacity(events.len());
    for event in events {
        match event {
            Event::Start(Tag::Table(_)) => {
                extended.push(Event::Html(CowStr::from("<div class=\"vados-table\">")));
                extended.push(event);
            }
            Event::End(TagEnd::Table) => {
                extended.push(event);
                extended.push(Event::Html(CowStr::from("</div>\n")));
            }
            other => extended.push(other),
        }
    }
    extended
}

/// GitHub's anchor for a heading: lower case, without punctuation other
/// than `-` and `_`, spaces as `-`.
pub(crate) fn slug(text: &str) -> String {
    text.trim()
        .chars()
        .flat_map(char::to_lowercase)
        .filter_map(|c| match c {
            ' ' => Some('-'),
            '-' | '_' => Some(c),
            c if c.is_alphanumeric() => Some(c),
            _ => None,
        })
        .collect()
}

fn unique(slug: String, used: &mut HashMap<String, usize>) -> String {
    match used.get_mut(&slug) {
        None => {
            used.insert(slug.clone(), 1);
            slug
        }
        Some(count) => {
            let numbered = format!("{slug}-{count}");
            *count += 1;
            used.insert(numbered.clone(), 1);
            numbered
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pulldown_cmark::html;

    fn render(text: &str) -> String {
        let mut out = String::new();
        html::push_html(&mut out, extend(parser(text)).into_iter());
        out
    }

    #[test]
    fn headings_get_github_anchors() {
        for (heading, id) in [
            ("Getting started", "getting-started"),
            ("`main.json`", "mainjson"),
            (
                "Moving an existing site to Bulma 1.0",
                "moving-an-existing-site-to-bulma-10",
            ),
            ("`vados page add-tag` -- tags", "vados-page-add-tag----tags"),
            ("Café & bar", "café--bar"),
            ("snake_case", "snake_case"),
        ] {
            assert_eq!(slug(heading), id, "{heading}");
        }
        let out = render("# Title\n\n## `main.json`\n\ntext\n\n### Emphasised *word*\n");
        assert!(out.contains("<h1 id=\"title\">Title</h1>"), "{out}");
        assert!(
            out.contains("<h2 id=\"mainjson\"><code>main.json</code></h2>"),
            "{out}"
        );
        assert!(out.contains("<h3 id=\"emphasised-word\">"), "{out}");
    }

    #[test]
    fn repeated_headings_are_numbered_as_on_github() {
        let out = render("## Notes\n\n## Notes\n\n## Notes-1\n\n## Notes\n");
        let ids: Vec<&str> = out
            .split("id=\"")
            .skip(1)
            .map(|s| s.split('"').next().unwrap())
            .collect();
        assert_eq!(ids, ["notes", "notes-1", "notes-1-1", "notes-2"]);
    }

    #[test]
    fn tables_render_with_a_header_and_scroll_in_their_own_box() {
        let out = render("| Key | Type |\n|-----|:----:|\n| `a` | string |\n\nAfter\n");
        assert!(
            out.starts_with("<div class=\"vados-table\"><table><thead><tr><th>Key</th>"),
            "{out}"
        );
        assert!(out.contains("<td><code>a</code></td>"), "{out}");
        assert!(out.contains("</table>\n</div>\n<p>After</p>"), "{out}");
        // Not a table without the delimiter row.
        assert!(!render("a | b\n").contains("<table>"));
    }
}
