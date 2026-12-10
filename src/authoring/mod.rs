//! Content-authoring subcommands that operate on a project that already
//! exists: `page new`, `image add`, `page add-image`, `social
//! add`/`update`/`remove`, `footer set`, `menu add-item`, `page
//! add-luma-event`, `page enable-feed`, `page set-event`, `page enable-agenda`,
//! `page set-noindex`, `search enable`, `contact enable`/`disable`, `spare-tile set`/`remove`, `navbar set`. Unlike `generate`/`check`, which
//! read a whole source and image tree, and unlike `init`, which creates one
//! from nothing, each of these touches one file for one reason -- see `vados.allium`'s comment
//! introducing `PageCreationRun` and its siblings.

pub mod contact;
pub mod feed;
pub mod image_registry;
pub mod luma;
pub mod menu;
pub mod page;
pub mod site_features;
pub mod social;
