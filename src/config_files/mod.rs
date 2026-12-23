//! The configuration files of a site, one module per file: `main.json`,
//! `page.json`, `menu.json` and `images.json`.

mod contact;
mod images_json;
mod main_json;
mod menu_json;
mod page_json;

pub(crate) use contact::*;
pub(crate) use images_json::*;
pub(crate) use main_json::*;
pub(crate) use menu_json::*;
pub(crate) use page_json::*;
// Public through `feed` and `authoring`.
pub use main_json::is_site_url;
pub use page_json::ChildOrder;

// Every config struct below derives `Serialize` as well as `Deserialize`:
// the content-authoring commands (`page new`, `image add`, `page add-image`,
// `social add`/`update`/`remove`, `footer set`, `menu add-item`) read one of
// these back, change the one thing they were asked to, and write the whole
// struct out again -- so the shape read and the shape written must always be
// exactly the same one. `generate`/`check` only ever read these, so before
// those commands existed there was nothing to round-trip.
//
// In tests they also derive `JsonSchema`, which generates the published
// schemas in `schemas/` (see `crate::schemas`). Their `///` comments become
// the descriptions editors show while a site's author types, so they are
// written for that author; notes for maintainers use `//`.

/// The JSON Schema `vados init` and the authoring commands point new files
/// to, published from the repository at this version's tag.
pub(crate) fn schema_url(file: &str) -> String {
    let stem = file.trim_end_matches(".json");
    format!(
        "https://raw.githubusercontent.com/gklijs/vados/v{}/schemas/{stem}.schema.json",
        env!("CARGO_PKG_VERSION")
    )
}
