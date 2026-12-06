use std::{env, process::Command};

fn main() {
    for key in [
        "FERROIDE_PRODUCT",
        "FERROIDE_BRANCH",
        "FERROIDE_BUILD",
        "FERROIDE_FIX",
        "SOURCE_DATE_EPOCH",
    ] {
        println!("cargo:rerun-if-env-changed={key}");
    }

    let version = env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let branch = env::var("FERROIDE_BRANCH")
        .ok()
        .filter(|branch| !branch.is_empty())
        .unwrap_or_else(|| branch_from_version(&version));

    let build = env::var("FERROIDE_BUILD")
        .ok()
        .filter(|build| !build.is_empty())
        .or_else(git_commit_count)
        .unwrap_or_else(|| "SNAPSHOT".to_string());

    let fix = env::var("FERROIDE_FIX")
        .ok()
        .filter(|fix| !fix.is_empty())
        .unwrap_or_else(|| "0".to_string());

    let product = env::var("FERROIDE_PRODUCT")
        .ok()
        .filter(|product| !product.is_empty())
        .unwrap_or_else(|| "FE".to_string());

    let build_number = if branch == "0" || build == "SNAPSHOT" {
        format!("{product}-{branch}.SNAPSHOT")
    } else {
        format!("{product}-{branch}.{build}.{fix}")
    };

    println!("cargo:rustc-env=FERROIDE_PRODUCT={product}");
    println!("cargo:rustc-env=FERROIDE_BRANCH={branch}");
    println!("cargo:rustc-env=FERROIDE_BUILD={build}");
    println!("cargo:rustc-env=FERROIDE_FIX={fix}");
    println!("cargo:rustc-env=FERROIDE_BUILD_NUMBER={build_number}");
    println!(
        "cargo:rustc-env=FERROIDE_GIT_SHA={}",
        git_stdout(&["rev-parse", "--short=12", "HEAD"]).unwrap_or_else(|| "unknown".into())
    );
    println!(
        "cargo:rustc-env=FERROIDE_GIT_DIRTY={}",
        git_dirty().unwrap_or_else(|| "unknown".into())
    );
    println!(
        "cargo:rustc-env=FERROIDE_BUILD_DATE={}",
        env::var("SOURCE_DATE_EPOCH").unwrap_or_else(|_| "unknown".into())
    );
}

/// Derive the release branch from a `YYYY.R.P` version.
///
/// 2027.1.0 -> 271, 2028.2.3 -> 282.
fn branch_from_version(version: &str) -> String {
    let mut parts = version.split('.');
    let major = parts.next().and_then(|part| part.parse::<u32>().ok());
    let minor = parts.next().and_then(|part| part.parse::<u32>().ok());

    match (major, minor) {
        (Some(major), Some(minor))
            if (2000..=2099).contains(&major) && (1..=9).contains(&minor) =>
        {
            ((major % 100) * 10 + minor).to_string()
        }
        _ => "0".to_string(),
    }
}

fn git_commit_count() -> Option<String> {
    let count = git_stdout(&["rev-list", "--count", "HEAD"])?;
    count.parse::<u32>().ok().map(|count| count.to_string())
}

fn git_dirty() -> Option<String> {
    let status = git_stdout(&["status", "--porcelain"])?;
    Some(if status.is_empty() { "0" } else { "1" }.to_string())
}

fn git_stdout(args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(env::var("CARGO_MANIFEST_DIR").ok()?)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
