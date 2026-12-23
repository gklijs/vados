//! `images.json`: the images in a directory of the image source.
use super::schema_url;
use serde::{Deserialize, Serialize};

/// One image to publish.
#[derive(Debug, Deserialize, Serialize, Clone)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ImageReference {
    /// The image's caption.
    pub(crate) title: Option<String>,
    /// The image file, in the same directory as this images.json.
    pub(crate) file_name: String,
    /// What the image shows, for readers who can't see it. Required.
    pub(crate) alt_text: String,
}

/// The images to publish from one directory: `images.json` in a directory
/// of the image tree.
#[derive(Debug, Deserialize, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields, title = "vados images.json"))]
pub(crate) struct ImageList {
    /// The JSON Schema this file follows, so editors can complete and check
    /// it. vados itself ignores it.
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub(crate) schema: Option<String>,
    /// A title for the directory's images.
    pub(crate) title: Option<String>,
    /// The images, each published as responsive AVIF and WebP variants.
    pub(crate) list: Vec<ImageReference>,
}

impl ImageList {
    /// An images.json with no images yet, as an authoring command creates it.
    pub(crate) fn new() -> ImageList {
        ImageList {
            schema: Some(schema_url("images.json")),
            title: None,
            list: vec![],
        }
    }
}
