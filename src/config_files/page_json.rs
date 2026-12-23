//! `page.json`: one page, and the pages a feed, agenda or `latest` draws from.
use super::schema_url;
use crate::bulma::Color;
use crate::event::DeclaredEvent;
use crate::luma::LumaEvent;
use serde::{Deserialize, Serialize};

/// Which pages a feed, agenda or search draws from; the same idea as
/// `latest`. See `vados.allium`'s `PageSelection`.
pub(crate) struct PageSelection<'a> {
    /// `None` selects every page.
    pub(crate) sources: Option<Vec<&'a str>>,
    pub(crate) depth: Option<u32>,
    pub(crate) include_unlisted: bool,
}

impl PageSelection<'_> {
    /// Whether the selection takes the page at `path`.
    pub(crate) fn selects(&self, path: &str, listed: bool) -> bool {
        (listed || self.include_unlisted)
            && match &self.sources {
                Some(sources) => sources
                    .iter()
                    .any(|source| is_below(path, source, self.depth)),
                // Every page, or those within `depth` levels of the home page.
                None => self
                    .depth
                    .is_none_or(|d| path.split('/').filter(|s| !s.is_empty()).count() as u32 <= d),
            }
    }
}

/// Whether `path` is below `source`, at most `depth` levels down when given.
pub(crate) fn is_below(path: &str, source: &str, depth: Option<u32>) -> bool {
    let rest = if source == "/" {
        path.strip_prefix('/')
    } else {
        path.strip_prefix(source).and_then(|r| r.strip_prefix('/'))
    };
    rest.filter(|r| !r.is_empty())
        .is_some_and(|r| depth.is_none_or(|d| r.split('/').count() as u32 <= d))
}

/// The pattern of a page's `date` and `updated`, for the published schema.
#[cfg(test)]
pub(crate) const PAGE_DATE_PATTERN: &str = r"^\d{4}-\d{2}-\d{2}(T\d{2}:\d{2}(:\d{2})?)?$";

/// One page: the `page.json` in each directory of the source tree.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields, title = "vados page.json"))]
#[serde(rename_all = "camelCase")]
pub(crate) struct PageConfig {
    /// The JSON Schema this file follows, so editors can complete and check
    /// it. vados itself ignores it.
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub(crate) schema: Option<String>,
    /// The page's title: its heading, and its name in menus and tiles.
    pub(crate) title: String,
    /// A line shown under the title.
    pub(crate) sub_title: Option<String>,
    /// The page's hero image, as an image reference: the image's directory
    /// in the image tree and its file name without extension, such as
    /// `/team/alice`.
    pub(crate) image: Option<String>,
    /// A Material Design Icons name, such as `home` or `rss`, shown with the
    /// page in menus.
    pub(crate) icon: Option<String>,
    /// A short description of the page for search engines, link previews,
    /// feeds and the tiles advertising it.
    pub(crate) summary: Option<String>,
    /// The page's content: inline HTML, or the name of a `.md` or `.html`
    /// file in the page's directory.
    pub(crate) content: String,
    /// Where the page comes among its siblings when they are ordered by
    /// `order`: lower first, then by title.
    pub(crate) order: Option<u32>,
    /// Tiles in the left column below the page's content.
    pub(crate) left_notifications: Option<Vec<Notification>>,
    /// Tiles in the right column below the page's content.
    pub(crate) right_notifications: Option<Vec<Notification>>,
    /// Events hosted on Luma, shown after the page's content.
    // Left out of page.json entirely when there are none, so pages that never
    // use Luma don't grow a `"lumaEvents": null` line on every rewrite.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) luma_events: Option<Vec<LumaEvent>>,
    /// When the page was published: `YYYY-MM-DD`, optionally with a time,
    /// such as `2026-10-22T09:30`.
    // Kept as the raw text so a malformed date is reported against this one
    // field instead of making the whole page.json unreadable. See
    // `vados.allium`'s `Page.date`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, schemars(pattern(PAGE_DATE_PATTERN)))]
    pub(crate) date: Option<String>,
    /// When the page last changed meaningfully, in the same form as `date`.
    // See `vados.allium`'s `Page.updated`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, schemars(pattern(PAGE_DATE_PATTERN)))]
    pub(crate) updated: Option<String>,
    /// `false` publishes the page but keeps it out of menus, side tiles,
    /// feeds, the site search and the sitemap.
    // See `vados.allium`'s `Page.listed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) listed: Option<bool>,
    /// How this page's children are ordered in menus and tiles; `order`
    /// when absent.
    // See `vados.allium`'s `Page.child_order`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) child_order: Option<ChildOrder>,
    /// Publishes an Atom feed of the page's dated children at the page's
    /// path plus `/feed.xml`: `true`, or the feed's settings. Needs
    /// main.json's `siteUrl`.
    // See `vados.allium`'s `Page.feed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) feed: Option<FeedSetting>,
    /// Shows the newest dated pages from elsewhere in the site as tiles.
    // See `vados.allium`'s `Page.latest_sources`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) latest: Option<LatestConfig>,
    /// Keeps the page out of search results, the site search and the
    /// sitemap, while it stays listed in menus.
    // See `vados.allium`'s `Page.noindex`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) noindex: Option<bool>,
    /// The topics the page is about, such as `["accessibility", "events"]`.
    /// Each topic gets a page listing the pages tagged with it.
    // See `vados.allium`'s `Page.tags`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) tags: Vec<String>,
    /// Makes the page an event.
    // See `vados.allium`'s `Event`. An event that doesn't match is still read,
    // so `check` can report it, but the schema only describes a valid one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, schemars(with = "Option<crate::event::EventConfig>"))]
    pub(crate) event: Option<DeclaredEvent>,
    /// Lists events from elsewhere on this page, soonest first: `true` for
    /// those below it, or which pages to take them from.
    // See `vados.allium`'s `Page.agenda`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) agenda: Option<AgendaSetting>,
}

/// `true` or `false`, or which pages to list events from.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(untagged)]
pub(crate) enum AgendaSetting {
    Enabled(bool),
    Configured(AgendaConfig),
}

/// Which pages an agenda lists events from.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone, Default)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct AgendaConfig {
    /// Events on pages below this path, or these paths. The pages below
    /// this one when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) from: Option<OneOrMany>,
    /// How many levels below `from` to look; any depth when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) depth: Option<u32>,
    /// Also list events on pages with `"listed": false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) include_unlisted: Option<bool>,
}

impl AgendaConfig {
    pub(crate) fn selection<'a>(&'a self, page_path: &'a str) -> PageSelection<'a> {
        PageSelection {
            sources: Some(self.from.as_ref().map_or(vec![page_path], OneOrMany::paths)),
            depth: self.depth,
            include_unlisted: self.include_unlisted.unwrap_or(false),
        }
    }
}

/// Which sections to take the newest dated pages from, how many, and how
/// deep below each to look.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct LatestConfig {
    /// A section's path, such as `/blog`, or a list of them.
    pub(crate) from: OneOrMany,
    /// How many pages to show; 4 when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) limit: Option<u32>,
    /// How many levels below a section to look; any depth when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) depth: Option<u32>,
}

impl LatestConfig {
    /// How many pages are shown when page.json doesn't say.
    pub(crate) const DEFAULT_LIMIT: u32 = 4;

    pub(crate) fn get_limit(&self) -> u32 {
        self.limit.unwrap_or(Self::DEFAULT_LIMIT)
    }
    pub(crate) fn sources(&self) -> Vec<&str> {
        self.from.paths()
    }
}

/// A page's path, such as `/blog`, or a list of them.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(untagged)]
pub(crate) enum OneOrMany {
    One(String),
    Many(Vec<String>),
}

impl OneOrMany {
    pub(crate) fn paths(&self) -> Vec<&str> {
        match self {
            OneOrMany::One(s) => vec![s.as_str()],
            OneOrMany::Many(v) => v.iter().map(String::as_str).collect(),
        }
    }
}

impl PageConfig {
    /// The page's feed settings, if it publishes a feed at all.
    pub(crate) fn get_feed(&self) -> Option<FeedConfig> {
        match &self.feed {
            None | Some(FeedSetting::Enabled(false)) => None,
            Some(FeedSetting::Enabled(true)) => Some(FeedConfig::default()),
            Some(FeedSetting::Configured(c)) => Some(c.clone()),
        }
    }
    /// The page's agenda settings, if it shows an agenda at all.
    pub(crate) fn get_agenda(&self) -> Option<AgendaConfig> {
        match &self.agenda {
            None | Some(AgendaSetting::Enabled(false)) => None,
            Some(AgendaSetting::Enabled(true)) => Some(AgendaConfig::default()),
            Some(AgendaSetting::Configured(c)) => Some(c.clone()),
        }
    }
}

/// `true` or `false`, or the feed's settings.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(untagged)]
pub(crate) enum FeedSetting {
    Enabled(bool),
    Configured(FeedConfig),
}

/// A feed's title, size and entries.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone, Default)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct FeedConfig {
    /// The feed's title; the site title plus the page's when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) title: Option<String>,
    /// How many entries the feed holds; 20 when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) limit: Option<u32>,
    /// Takes entries from below this path, or these paths, instead of the
    /// page's own direct children.
    // See `vados.allium`'s `Page.feed_entries`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) from: Option<OneOrMany>,
    /// How many levels below `from` to look: any depth when `from` is
    /// given, only direct children when it isn't.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) depth: Option<u32>,
    /// Also takes pages with `"listed": false`, which feeds otherwise leave
    /// out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) include_unlisted: Option<bool>,
    /// What an entry carries; the page's full content when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) content: Option<FeedContent>,
}

/// What a feed entry carries: `full` content, or only the `summary`.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone, Copy)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub(crate) enum FeedContent {
    Full,
    // Only the `summary`, for a page that has one.
    Summary,
}

impl FeedConfig {
    /// How many entries a feed holds when page.json doesn't say.
    pub(crate) const DEFAULT_LIMIT: u32 = 20;

    pub(crate) fn get_limit(&self) -> u32 {
        self.limit.unwrap_or(Self::DEFAULT_LIMIT)
    }
    /// Which pages this feed may list, before leaving out undated ones.
    pub(crate) fn selection<'a>(&'a self, page_path: &'a str) -> PageSelection<'a> {
        PageSelection {
            sources: Some(self.from.as_ref().map_or(vec![page_path], OneOrMany::paths)),
            // Without `from` it stays the direct children it always was.
            depth: self.depth.or(self.from.is_none().then_some(1)),
            include_unlisted: self.include_unlisted.unwrap_or(false),
        }
    }
}

/// How a page orders its children in menus and tiles: `order` (by
/// `order`, then title), `dateDesc` (newest first) or `dateAsc` (oldest
/// first). Undated children come last.
// See `vados.allium`'s `ChildOrder`.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone, Copy, Default)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ChildOrder {
    // By `order`, then title.
    #[default]
    Order,
    // Newest first; children without a date come last.
    DateDesc,
    // Oldest first; children without a date come last.
    DateAsc,
}

impl PageConfig {
    pub(crate) fn new(path: &str) -> PageConfig {
        let last = path.split('/').next_back().unwrap();
        PageConfig {
            schema: Some(schema_url("page.json")),
            title: String::from(last),
            sub_title: None,
            image: None,
            icon: None,
            summary: None,
            content: format!("<p>{}</p>", last),
            order: None,
            left_notifications: None,
            right_notifications: None,
            luma_events: None,
            date: None,
            updated: None,
            listed: None,
            child_order: None,
            feed: None,
            latest: None,
            noindex: None,
            tags: vec![],
            event: None,
            agenda: None,
        }
    }
}

/// A tile below a page's content.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct Notification {
    /// The tile's text: inline HTML, or the name of a `.md` or `.html` file
    /// in the page's directory.
    pub(crate) content: String,
    /// The tile's heading.
    pub(crate) title: Option<String>,
    /// An image reference, such as `/team/alice`, shown in the tile.
    pub(crate) image: Option<String>,
    /// Where the tile links to: a page's path or a full URL.
    pub(crate) url: Option<String>,
    /// The tile's Bulma colour; `Info` or `Link` when absent, depending on
    /// the tile.
    pub(crate) color: Option<Color>,
}
