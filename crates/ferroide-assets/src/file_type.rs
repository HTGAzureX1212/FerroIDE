//! Extension to file-type icon mapping.
//!
//! Only the IntelliJ platform's default file types are mapped. Anything else
//! falls back to the generic text/unknown icons and is left to plugins.

use std::ffi::OsStr;

use crate::icons::FileTypeIcon;

/// Pick the platform default icon for a file.
///
/// Extension-only: filename-specific types (Dockerfile, Jenkinsfile, …) and
/// language-specific types (Rust, Kotlin, …) are provided by plugins.
pub fn file_icon(extension: Option<&OsStr>) -> FileTypeIcon {
    let Some(extension) = extension.and_then(OsStr::to_str) else {
        return FileTypeIcon::TEXT;
    };
    let extension = extension.to_ascii_lowercase();

    match extension.as_str() {
        "zip" | "jar" | "war" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "7z" | "rar" => {
            FileTypeIcon::ARCHIVE
        }
        "as" => FileTypeIcon::ACTION_SCRIPT,
        "aj" => FileTypeIcon::ASPECT_J,
        "bzl" => FileTypeIcon::BAZEL,
        "bin" | "dat" | "wasm" | "o" | "a" => FileTypeIcon::BINARY_DATA,
        "c" => FileTypeIcon::C,
        "cfg" | "conf" | "ini" => FileTypeIcon::CONFIG,
        "cpp" | "cc" | "cxx" | "hpp" | "hxx" | "hh" => FileTypeIcon::CPP,
        "cs" => FileTypeIcon::CSHARP,
        "css" => FileTypeIcon::CSS,
        "csv" | "tsv" => FileTypeIcon::CSV,
        "ttf" | "otf" | "woff" | "woff2" => FileTypeIcon::FONT,
        "gradle" => FileTypeIcon::GRADLE,
        "graphql" | "gql" => FileTypeIcon::GRAPHQL,
        "groovy" => FileTypeIcon::GROOVY,
        "h" => FileTypeIcon::H,
        "hprof" => FileTypeIcon::HPROF,
        "html" | "htm" => FileTypeIcon::HTML,
        "http" => FileTypeIcon::HTTP,
        "iml" => FileTypeIcon::IDEA_MODULE,
        "idl" => FileTypeIcon::IDL,
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "ico" | "tif" | "tiff" | "svg" => {
            FileTypeIcon::IMAGE
        }
        "java" => FileTypeIcon::JAVA,
        "class" => FileTypeIcon::JAVA_CLASS,
        "js" | "mjs" | "cjs" | "jsx" => FileTypeIcon::JAVA_SCRIPT,
        "jfr" => FileTypeIcon::JFR,
        "json" => FileTypeIcon::JSON,
        "jsp" => FileTypeIcon::JSP,
        "jspx" => FileTypeIcon::JSPX,
        "ipynb" => FileTypeIcon::JUPYTER,
        "md" | "markdown" => FileTypeIcon::MARKDOWN,
        "exe" | "dll" | "msi" => FileTypeIcon::MICROSOFT_WINDOWS,
        "patch" | "diff" => FileTypeIcon::PATCH,
        "pl" | "pm" => FileTypeIcon::PERL,
        "properties" => FileTypeIcon::PROPERTIES,
        "rst" => FileTypeIcon::RST,
        "sh" | "bash" | "zsh" | "fish" => FileTypeIcon::SHELL,
        "map" => FileTypeIcon::SOURCE_MAP,
        "sql" => FileTypeIcon::SQL,
        "swift" => FileTypeIcon::SWIFT_LANG,
        "tf" | "tfvars" => FileTypeIcon::TERRAFORM,
        "txt" | "log" | "text" => FileTypeIcon::TEXT,
        "toml" => FileTypeIcon::TOML,
        "ts" | "tsx" | "mts" | "cts" => FileTypeIcon::TYPE_SCRIPT,
        "vue" => FileTypeIcon::VUE,
        "wsdl" => FileTypeIcon::WSDL,
        "xhtml" => FileTypeIcon::XHTML,
        "xml" => FileTypeIcon::XML,
        "xsd" => FileTypeIcon::XSD,
        "yaml" | "yml" => FileTypeIcon::YAML,
        _ => FileTypeIcon::UNKNOWN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_platform_defaults() {
        assert_eq!(file_icon(Some(OsStr::new("toml"))), FileTypeIcon::TOML);
        assert_eq!(file_icon(Some(OsStr::new("YML"))), FileTypeIcon::YAML);
        assert_eq!(file_icon(Some(OsStr::new("md"))), FileTypeIcon::MARKDOWN);
        assert_eq!(file_icon(Some(OsStr::new("rs"))), FileTypeIcon::UNKNOWN);
        assert_eq!(file_icon(None), FileTypeIcon::TEXT);
    }
}
