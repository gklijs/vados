//! The documentation site in `site/`, built with vados itself, for tests that
//! keep it in step with the code: the configuration reference, the Bulma
//! module list and the JSON examples.

use std::fs;
use std::path::{Path, PathBuf};

/// The documentation's source tree.
pub(crate) fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("site/root")
}

/// The Markdown content of the page at `path`, such as `configuration` or
/// `guides/look-and-feel`.
pub(crate) fn page(path: &str) -> String {
    let file = root().join(path).join("content.md");
    fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

/// Every Markdown file of the documentation, and the README.
pub(crate) fn markdown() -> Vec<(PathBuf, String)> {
    let readme = Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md");
    walkdir::WalkDir::new(root())
        .into_iter()
        .map(|entry| entry.unwrap().into_path())
        .filter(|path| path.extension().is_some_and(|e| e == "md"))
        .chain(std::iter::once(readme))
        .map(|path| {
            let text = fs::read_to_string(&path).unwrap();
            (path, text)
        })
        .collect()
}
