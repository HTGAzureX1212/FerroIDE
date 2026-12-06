//! Compile-time build identity for FerroIDE.
//!
//! The build script derives the release branch from the Cargo version and
//! accepts CI counters through environment variables. Local builds without CI
//! fall back to the git commit count or `SNAPSHOT`.

/// The marketing version from Cargo.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The product code used in build numbers.
pub const PRODUCT: &str = env!("FERROIDE_PRODUCT");

/// The release branch, derived from the `YYYY.R` version.
pub const BRANCH: &str = env!("FERROIDE_BRANCH");

/// The build counter within the branch.
pub const BUILD: &str = env!("FERROIDE_BUILD");

/// The product/rebuild counter.
pub const FIX: &str = env!("FERROIDE_FIX");

/// The full build number, for example `FE-271.184.1`.
pub const BUILD_NUMBER: &str = env!("FERROIDE_BUILD_NUMBER");

/// The short git commit SHA, or `unknown`.
pub const GIT_SHA: &str = env!("FERROIDE_GIT_SHA");

/// `1` when the worktree was dirty, `0` when clean, or `unknown`.
pub const GIT_DIRTY: &str = env!("FERROIDE_GIT_DIRTY");

/// The reproducible build timestamp source, or `unknown`.
pub const BUILD_DATE: &str = env!("FERROIDE_BUILD_DATE");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_number_is_consistent() {
        assert!(BUILD_NUMBER.starts_with(PRODUCT));
        assert!(BRANCH.chars().all(|c| c.is_ascii_digit()));
        assert!(BUILD.chars().all(|c| c.is_ascii_digit()) || BUILD == "SNAPSHOT");
        assert!(FIX.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn branch_is_derived_from_the_version() {
        let mut parts = env!("CARGO_PKG_VERSION").split('.');
        let major: u32 = parts.next().unwrap().parse().unwrap();
        let minor: u32 = parts.next().unwrap().parse().unwrap();
        let expected = ((major % 100) * 10 + minor).to_string();

        assert_eq!(BRANCH, expected);
        assert!(BUILD_NUMBER.starts_with(&format!("{PRODUCT}-{expected}.")));
    }
}
