use std::path::{Path, PathBuf};

/// Resolve the repository root at runtime.
///
/// Binaries built on the host are copied into a test guest whose repository lives
/// at a different absolute path, so the compile-time `CARGO_MANIFEST_DIR` is only
/// a fallback. `BLOCK_STORAGE_REPO` lets the runner point a binary at the
/// repository it should actually use (evidence output, tool roots, fixtures).
pub fn repo_root() -> PathBuf {
    let override_dir = std::env::var_os("BLOCK_STORAGE_REPO").filter(|dir| !dir.is_empty());
    if let Some(dir) = override_dir {
        return PathBuf::from(dir);
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("rust crate must have a repository parent")
        .to_path_buf()
}
