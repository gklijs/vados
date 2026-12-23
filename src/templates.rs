use crate::bulma::{ImageType, TilePlacement};
use crate::config_files::SpareTileLink;
use crate::structure::MenuType::Internal;
use crate::structure::{Item, MenuItem, SocialItem};
use crate::ui_text::UiText;
use askama::Template;

#[derive(Template)]
#[template(path = "page.html")]
pub(crate) struct PageTemplate<'a> {
    pub(crate) mermaid_script: Option<&'a str>,
    /// Integrity hashes for the default Mermaid module and its chunks; see
    /// `mermaid::import_map`.
    pub(crate) mermaid_import_map: Option<&'a str>,
    pub(crate) markdown_href: Option<String>,
    /// The page's own title, as link previews show it next to the site name.
    pub(crate) title: &'a str,
    /// What browser tabs and search results show: the page title followed by
    /// the site title. See `document_title`.
    pub(crate) document_title: String,
    pub(crate) site_title: &'a str,
    pub(crate) fediverse_creator: Option<&'a str>,
    pub(crate) preview: LinkPreview,
    /// The page's JSON-LD, already escaped for a `<script>` element.
    pub(crate) structured_data: Option<String>,
    pub(crate) description: Option<&'a str>,
    pub(crate) language: &'a str,
    pub(crate) ui: &'a UiText,
    pub(crate) favicon_href: Option<&'a str>,
    pub(crate) favicon_type: Option<&'a str>,
    pub(crate) feeds: Vec<FeedLink>,
    pub(crate) background_class: &'a str,
    pub(crate) data_theme: Option<&'a str>,
    pub(crate) stretch_side_notification: bool,
    /// Adds `comfortable_typography.css` to the inline style.
    pub(crate) comfortable_typography: bool,
    /// The inline Speculation Rules, already escaped for a `<script>`
    /// element; see `speculation::speculation_rules`.
    pub(crate) speculation_rules: Option<&'a str>,
    /// Adds `view_transitions.css` to the inline style.
    pub(crate) view_transitions: bool,
    pub(crate) navigation: &'a str,
    pub(crate) breadcrumbs: Option<String>,
    pub(crate) side_menu: Option<&'a String>,
    pub(crate) main_content: &'a str,
    pub(crate) luma_events: Option<String>,
    /// Left and right child tiles, row by row; see `in_reading_order`.
    pub(crate) child_tiles: &'a Vec<String>,
    pub(crate) side_notifications: &'a Vec<String>,
    pub(crate) footer: &'a str,
    pub(crate) css_links: &'a [String],
    pub(crate) js_links: &'a [String],
    pub(crate) luma_button_script: Option<&'a str>,
    /// `<meta name="robots">`: see `Item.noindex`.
    pub(crate) robots: &'a str,
    /// What vados adds to this page's main area itself: an agenda or search.
    pub(crate) page_extra: Option<String>,
    /// Scripts only this page needs, after the site's own.
    pub(crate) page_scripts: Vec<&'a str>,
}

/// What a page tells link previews (Open Graph, X cards) and search engines
/// about itself beyond its title and description. Everything given as a full
/// URL is only there when the site URL is known.
pub(crate) struct LinkPreview {
    /// `article` for a dated page, `website` otherwise.
    pub(crate) og_type: &'static str,
    /// The site language as Open Graph writes it, `nl_NL`, or `None` when
    /// it has no territory vados can tell.
    pub(crate) locale: Option<String>,
    pub(crate) published_time: Option<String>,
    /// The page's own address in full, as its canonical URL.
    pub(crate) url: Option<String>,
    pub(crate) image: Option<LinkPreviewImage>,
}

pub(crate) struct LinkPreviewImage {
    pub(crate) url: String,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) alt: String,
}

/// One field of a contact form as the page shows it.
pub(crate) struct ContactFieldView {
    pub(crate) key: &'static str,
    pub(crate) label: &'static str,
    pub(crate) required: bool,
    pub(crate) multiline: bool,
    pub(crate) input_type: &'static str,
    pub(crate) autocomplete: &'static str,
}

#[derive(Template)]
#[template(path = "contact_form.html")]
pub(crate) struct ContactFormTemplate<'a> {
    pub(crate) ui: &'a UiText,
    pub(crate) action: String,
    /// What the backend needs on the `<form>` itself, such as Netlify's.
    pub(crate) form_attributes: Vec<(&'static str, String)>,
    pub(crate) hidden_fields: Vec<(String, String)>,
    pub(crate) honeypot: Option<&'a str>,
    pub(crate) fields: Vec<ContactFieldView>,
    pub(crate) turnstile_site_key: Option<&'a str>,
    /// The widget's language: the site's primary language subtag.
    pub(crate) language: String,
}

/// One Luma event as the page shows it, its Luma addresses already built.
pub(crate) struct LumaEventView<'a> {
    pub(crate) event_id: &'a str,
    pub(crate) title: &'a str,
    pub(crate) event_url: String,
    pub(crate) embed_url: String,
    pub(crate) shows_event_page: bool,
    pub(crate) shows_register_button: bool,
    pub(crate) button_label: &'a str,
}

#[derive(Template)]
#[template(path = "luma_events.html")]
pub(crate) struct LumaEventsTemplate<'a> {
    pub(crate) events: Vec<LumaEventView<'a>>,
}

#[derive(Template)]
#[template(path = "navigation.html")]
pub(crate) struct NavigationTemplate<'a> {
    pub(crate) path: &'a str,
    pub(crate) ui: &'a UiText,
    pub(crate) site_title: &'a str,
    pub(crate) color: String,
    pub(crate) main_menu: &'a Vec<MenuItem>,
    pub(crate) socials: &'a Vec<SocialItem>,
    pub(crate) side_menu: Option<&'a String>,
}

#[derive(Template)]
#[template(path = "breadcrumbs.html")]
pub(crate) struct BreadcrumbsTemplate<'a> {
    pub(crate) ui: &'a UiText,
    pub(crate) crumbs: Vec<MenuItem>,
    pub(crate) last: MenuItem,
}

#[derive(Template)]
#[template(path = "side_menu.html")]
pub(crate) struct SideMenuTemplate<'a> {
    pub(crate) path: &'a str,
    pub(crate) menu_item: &'a MenuItem,
}

/// A page's date, both machine-readable (for `<time datetime>`) and as the
/// reader sees it.
pub(crate) struct DisplayDate {
    pub(crate) iso: String,
    pub(crate) text: String,
    /// How long the page takes to read, when the site shows that.
    pub(crate) reading_time: Option<String>,
}

impl DisplayDate {
    /// A page's date, with its reading time when it has one.
    pub(crate) fn of(item: &Item, ui: &UiText) -> Option<DisplayDate> {
        item.date.map(|date| DisplayDate {
            iso: date.to_string(),
            text: ui.format_date(&date),
            reading_time: item
                .reading_minutes
                .map(|n| ui.reading_time.replace("{n}", &n.to_string())),
        })
    }
}

/// A feed as a page links to it: in its `<head>` for feed readers to find,
/// and on the feed's own page for people to follow.
pub(crate) struct FeedLink {
    pub(crate) title: String,
    pub(crate) href: String,
}

#[derive(Template)]
#[template(path = "content.html")]
pub(crate) struct ContentTemplate<'a> {
    pub(crate) title: &'a str,
    pub(crate) sub_title: &'a Option<String>,
    pub(crate) date: Option<DisplayDate>,
    pub(crate) image: Option<String>,
    pub(crate) content: String,
    pub(crate) feed: Option<FeedLink>,
    pub(crate) event_details: Option<String>,
    /// The page's tags, linking to their pages.
    pub(crate) tags: Vec<TagLink>,
    pub(crate) ui: &'a UiText,
}

/// One of a page's tags, as the page shows it.
pub(crate) struct TagLink {
    pub(crate) name: String,
    /// The tag's page; `None` for a tag only unlisted pages carry.
    pub(crate) href: Option<String>,
}

/// The page listing every tag.
#[derive(Template)]
#[template(path = "tags.html")]
pub(crate) struct TagsOverviewTemplate {
    pub(crate) tags: Vec<TagOverviewEntry>,
}

pub(crate) struct TagOverviewEntry {
    pub(crate) name: String,
    pub(crate) href: String,
    /// "3 pages", in the site language.
    pub(crate) count: String,
}

#[derive(Template)]
#[template(path = "internal_notification.html")]
pub(crate) struct InternalNotificationTemplate<'a> {
    pub(crate) title: &'a Option<String>,
    pub(crate) sub_title: &'a Option<String>,
    pub(crate) date: Option<DisplayDate>,
    pub(crate) color: &'a str,
    pub(crate) url: &'a str,
    pub(crate) image: Option<String>,
    pub(crate) content: Option<String>,
    pub(crate) id: String,
    pub(crate) placement: TilePlacement,
}

#[derive(Template)]
#[template(path = "external_notification.html")]
pub(crate) struct ExternalNotificationTemplate<'a> {
    pub(crate) title: &'a Option<String>,
    pub(crate) color: &'a str,
    pub(crate) url: &'a str,
    pub(crate) image: Option<String>,
    pub(crate) content: String,
    pub(crate) id: String,
    pub(crate) placement: TilePlacement,
}

#[derive(Template)]
#[template(path = "content_notification.html")]
pub(crate) struct ContentNotificationTemplate<'a> {
    pub(crate) title: &'a Option<String>,
    pub(crate) color: &'a str,
    pub(crate) image: Option<String>,
    pub(crate) content: String,
    pub(crate) id: String,
    pub(crate) placement: TilePlacement,
}

#[derive(Template)]
#[template(path = "footer.html")]
pub(crate) struct FooterTemplate<'a> {
    pub(crate) content: &'a str,
}

#[derive(Template)]
#[template(path = "internal_image.html")]
pub(crate) struct InternalImageTemplate<'a> {
    pub(crate) ratio: &'a str,
    pub(crate) title: &'a str,
    pub(crate) image_type: ImageType,
    pub(crate) src: &'a str,
    pub(crate) srcset: &'a str,
    pub(crate) avif_srcset: &'a str,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) alt: &'a str,
}

#[derive(Template)]
#[template(path = "spare_tile.html")]
pub(crate) struct SpareTileTemplate<'a> {
    pub(crate) title: Option<&'a str>,
    pub(crate) links: &'a [SpareTileLink],
    pub(crate) start_class: &'a str,
    pub(crate) rows: usize,
}

#[derive(Template)]
#[template(path = "event_details.html")]
pub(crate) struct EventDetailsTemplate<'a> {
    pub(crate) ui: &'a UiText,
    pub(crate) status: Option<&'a str>,
    pub(crate) start: &'a str,
    pub(crate) when: String,
    pub(crate) rows: Vec<(&'static str, String)>,
    pub(crate) registration_url: Option<&'a str>,
    pub(crate) virtual_url: Option<&'a str>,
    pub(crate) calendar_href: Option<String>,
}

/// One line of an agenda.
pub(crate) struct AgendaEntry {
    pub(crate) url: String,
    pub(crate) title: String,
    pub(crate) start: String,
    /// When it's over, which decides when the browser hides it.
    pub(crate) ends: String,
    pub(crate) when: String,
    pub(crate) status: Option<&'static str>,
    pub(crate) summary: Option<String>,
}

#[derive(Template)]
#[template(path = "agenda.html")]
pub(crate) struct AgendaTemplate<'a> {
    pub(crate) ui: &'a UiText,
    pub(crate) events: Vec<AgendaEntry>,
    pub(crate) calendar_href: Option<String>,
}

#[derive(Template)]
#[template(path = "search.html")]
pub(crate) struct SearchTemplate<'a> {
    pub(crate) ui: &'a UiText,
    pub(crate) path: &'a str,
    pub(crate) index_href: &'a str,
}
