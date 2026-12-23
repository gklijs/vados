//! `menu.json`: the navbar and the social links.
use serde::{Deserialize, Serialize};

/// One entry of the main menu.
#[derive(Debug, Deserialize, Serialize, Clone)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct RawMenuItem {
    /// A page's path, such as `/blog`, or a full URL.
    pub(crate) url: String,
    /// The entry's text. Required for a full URL; a page's own title when
    /// absent.
    pub(crate) title: Option<String>,
    /// A Material Design Icons name, such as `home`; the page's own icon
    /// when absent.
    pub(crate) icon: Option<String>,
}

/// The pattern of a social link's `color`, for the published schema.
#[cfg(test)]
pub(crate) const HEX_COLOR_PATTERN: &str =
    "^#?([0-9A-Fa-f]{3}|[0-9A-Fa-f]{4}|[0-9A-Fa-f]{6}|[0-9A-Fa-f]{8})$";

/// A link to your profile on another site, shown as an icon on every page.
#[derive(Debug, Deserialize, Serialize, Clone)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct RawSocialItem {
    /// The profile address or mailto: email link, or a page of the site
    /// itself such as `/contact`. Common providers are recognised by host
    /// (with or without www.); `vados social add` lists them.
    pub(crate) url: String,
    /// A bundled icon name (Material Design Icons plus extra social logos). Required for a site vados doesn't
    /// recognise.
    pub(crate) icon: Option<String>,
    /// The icon's colour, in hex with or without `#`, such as `6364FF`.
    /// Required for a site vados doesn't recognise; it also overrides a
    /// recognised site's own colour.
    #[cfg_attr(test, schemars(pattern(HEX_COLOR_PATTERN)))]
    pub(crate) color: Option<String>,
    /// What screen readers announce for the link, which has no visible
    /// text. Required for a site vados doesn't recognise.
    // See `vados.allium`'s `SocialLink.label`. Required for a provider
    // `is_recognized_social_provider` doesn't recognise, the same as
    // `icon`/`color`.
    pub(crate) label: Option<String>,
}

/// The main menu and social links: `menu.json` in the root of the source
/// tree.
#[derive(Debug, Deserialize, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields, title = "vados menu.json"))]
#[serde(rename_all = "camelCase")]
pub(crate) struct MenuConfig {
    /// The JSON Schema this file follows, so editors can complete and check
    /// it. vados itself ignores it.
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub(crate) schema: Option<String>,
    /// The navbar's entries, in order.
    pub(crate) main_menu: Vec<RawMenuItem>,
    /// Links to your profiles on other sites, in order.
    pub(crate) socials: Vec<RawSocialItem>,
}
