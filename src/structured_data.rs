//! Structured data (schema.org JSON-LD) for search engines: a dated page is
//! described as a `BlogPosting`, the home page as the `WebSite` and the
//! `Person` or `Organization` behind it. See `vados.allium`'s `PagesCarryStructuredData`.

use crate::structure::Item;
use serde_json::{json, Map, Value};

/// What the whole site contributes to every page's structured data.
pub(crate) struct SiteFacts<'a> {
    pub(crate) site_title: &'a str,
    pub(crate) description: Option<&'a str>,
    /// The usable site URL, without a trailing slash.
    pub(crate) site_url: Option<&'a str>,
    pub(crate) author_name: &'a str,
    pub(crate) author_url: Option<&'a str>,
    /// The site owner's own profiles elsewhere: the social links.
    pub(crate) same_as: Vec<&'a str>,
    /// Set when the author is an organization rather than a person.
    pub(crate) organization: Option<OrganizationFacts<'a>>,
}

/// What an organization adds to the author's description.
pub(crate) struct OrganizationFacts<'a> {
    /// Only with a site URL and a known image.
    pub(crate) logo: Option<Logo>,
    pub(crate) parent: Option<ParentFacts<'a>>,
}

pub(crate) struct Logo {
    pub(crate) url: String,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

pub(crate) struct ParentFacts<'a> {
    pub(crate) name: &'a str,
    pub(crate) url: Option<&'a str>,
}

/// The page-specific facts, already resolved.
pub(crate) struct PageFacts<'a> {
    pub(crate) url: Option<&'a str>,
    pub(crate) description: Option<&'a str>,
    pub(crate) image_url: Option<&'a str>,
}

/// The page's JSON-LD, ready to sit in a `<script type="application/ld+json">`,
/// or `None` for a page with nothing to say: neither dated nor the home page.
pub(crate) fn structured_data(item: &Item, page: &PageFacts, site: &SiteFacts) -> Option<String> {
    let value = if let Some(event) = &item.event {
        event.to_structured_data(item, page.url, page.description, page.image_url)
    } else if let Some(date) = item.date {
        let mut posting = Map::new();
        posting.insert("@context".into(), json!("https://schema.org"));
        posting.insert("@type".into(), json!("BlogPosting"));
        posting.insert("headline".into(), json!(item.title));
        insert_some(&mut posting, "description", page.description);
        posting.insert("datePublished".into(), json!(date.to_rfc3339()));
        posting.insert(
            "dateModified".into(),
            json!(item.modified().unwrap_or(date).to_rfc3339()),
        );
        if let Some(image) = page.image_url {
            posting.insert("image".into(), json!([image]));
        }
        posting.insert("author".into(), author(site));
        if !item.tags.is_empty() {
            posting.insert("keywords".into(), json!(item.tags));
        }
        insert_some(&mut posting, "mainEntityOfPage", page.url);
        Value::Object(posting)
    } else if item.path == "/" {
        let mut website = Map::new();
        website.insert("@type".into(), json!("WebSite"));
        website.insert("name".into(), json!(site.site_title));
        insert_some(&mut website, "description", site.description);
        insert_some(&mut website, "url", page.url);
        json!({
            "@context": "https://schema.org",
            "@graph": [Value::Object(website), author(site)],
        })
    } else {
        return None;
    };
    // `</` would end the script element early, whatever the JSON says.
    Some(value.to_string().replace("</", "<\\/"))
}

/// The site's author: a `Person`, or an `Organization` with its logo and
/// the organization it is part of.
fn author(site: &SiteFacts) -> Value {
    let mut author = Map::new();
    let kind = if site.organization.is_some() {
        "Organization"
    } else {
        "Person"
    };
    author.insert("@type".into(), json!(kind));
    author.insert("name".into(), json!(site.author_name));
    let home = site.site_url.map(|u| format!("{u}/"));
    insert_some(&mut author, "url", site.author_url.or(home.as_deref()));
    if let Some(organization) = &site.organization {
        if let Some(logo) = &organization.logo {
            author.insert(
                "logo".into(),
                json!({
                    "@type": "ImageObject",
                    "url": logo.url,
                    "width": logo.width,
                    "height": logo.height,
                }),
            );
        }
        if let Some(parent) = organization.parent.as_ref().filter(|p| !p.name.is_empty()) {
            let mut value = Map::new();
            value.insert("@type".into(), json!("Organization"));
            value.insert("name".into(), json!(parent.name));
            insert_some(&mut value, "url", parent.url);
            author.insert("parentOrganization".into(), Value::Object(value));
        }
    }
    if !site.same_as.is_empty() {
        author.insert("sameAs".into(), json!(site.same_as));
    }
    Value::Object(author)
}

fn insert_some(map: &mut Map<String, Value>, key: &str, value: Option<&str>) {
    if let Some(v) = value {
        map.insert(key.into(), json!(v));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config_files::PageConfig;

    fn site() -> SiteFacts<'static> {
        SiteFacts {
            site_title: "My site",
            description: Some("About things"),
            site_url: Some("https://example.com"),
            author_name: "Jo",
            author_url: None,
            same_as: vec!["https://github.com/jo"],
            organization: None,
        }
    }

    fn item(path: &str, date: Option<&str>, updated: Option<&str>) -> Item {
        let mut config = PageConfig::new(path);
        config.title = String::from("A </script> post");
        config.date = date.map(String::from);
        config.updated = updated.map(String::from);
        Item::new(String::from(path), config)
    }

    #[test]
    fn a_dated_page_is_a_blog_posting() {
        let page = PageFacts {
            url: Some("https://example.com/blog/post"),
            description: Some("Summary"),
            image_url: Some("https://example.com/img/post-og.jpg"),
        };
        let json = structured_data(
            &item("/blog/post", Some("2026-10-22"), Some("2026-10-23T10:00")),
            &page,
            &site(),
        )
        .unwrap();
        assert!(!json.contains("</"));
        let value: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["@type"], "BlogPosting");
        assert_eq!(value["headline"], "A </script> post");
        assert_eq!(value["datePublished"], "2026-10-22T00:00:00Z");
        assert_eq!(value["dateModified"], "2026-10-23T10:00:00Z");
        assert_eq!(value["image"][0], "https://example.com/img/post-og.jpg");
        assert_eq!(value["author"]["name"], "Jo");
        assert_eq!(value["author"]["url"], "https://example.com/");
        assert_eq!(value["author"]["sameAs"][0], "https://github.com/jo");
        assert_eq!(value["mainEntityOfPage"], "https://example.com/blog/post");
    }

    #[test]
    fn the_home_page_is_the_website_and_its_author() {
        let page = PageFacts {
            url: Some("https://example.com/"),
            description: None,
            image_url: None,
        };
        let json = structured_data(&item("/", None, None), &page, &site()).unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["@graph"][0]["@type"], "WebSite");
        assert_eq!(value["@graph"][0]["url"], "https://example.com/");
        assert_eq!(value["@graph"][1]["@type"], "Person");
    }

    #[test]
    fn an_organization_author_has_its_logo_and_parent() {
        let mut site = site();
        site.organization = Some(OrganizationFacts {
            logo: Some(Logo {
                url: String::from("https://example.com/img/logo-w300.webp"),
                width: 300,
                height: 300,
            }),
            parent: Some(ParentFacts {
                name: "The Party",
                url: Some("https://party.example"),
            }),
        });
        let page = PageFacts {
            url: Some("https://example.com/"),
            description: None,
            image_url: None,
        };
        let json = structured_data(&item("/", None, None), &page, &site).unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();
        let author = &value["@graph"][1];
        assert_eq!(author["@type"], "Organization");
        assert_eq!(author["name"], "Jo");
        assert_eq!(
            author["logo"]["url"],
            "https://example.com/img/logo-w300.webp"
        );
        assert_eq!(author["logo"]["width"], 300);
        assert_eq!(author["parentOrganization"]["name"], "The Party");
        assert_eq!(author["parentOrganization"]["url"], "https://party.example");
        assert_eq!(author["sameAs"][0], "https://github.com/jo");

        let json =
            structured_data(&item("/blog/post", Some("2026-10-22"), None), &page, &site).unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["author"]["@type"], "Organization");
    }

    #[test]
    fn an_undated_page_has_none() {
        let page = PageFacts {
            url: None,
            description: None,
            image_url: None,
        };
        assert_eq!(
            structured_data(&item("/about", None, None), &page, &site()),
            None
        );
    }
}
