//! JetBrains platform icons bundled with FerroIDE.
//!
//! The SVGs live in `ferroide-assets/assets/icons` and are served by the
//! application asset source under `ferroide/icons/...`.
//!
//! Both icon types render through `img`, which rasterizes the SVG with its
//! real colors. GPUI's `Svg` element would flatten them into a monochrome
//! alpha mask tinted by the text color.
//!
//! `JbIcon` is a curated subset of UI icons; add a variant and the matching
//! SVG to grow it. `FileTypeIcon` covers the platform's default file types.

use gpui_kit::{Img, img};

/// A bundled JetBrains UI icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum JbIcon {
    Folder,
    ChevronRight,
    ChevronDown,
    ChevronUp,
    Replace,
    Filter,
    More,
    Download,
    Ssh,
    Plugin,
    Close,
    CollapseAll,
    Error,
    Project,
    Warning,
    Hide,
    Search,
    Settings,
    Run,
    Problems,
    Terminal,
}

impl JbIcon {
    /// Asset path served by the application asset source.
    pub const fn path(self) -> &'static str {
        match self {
            Self::Folder => "ferroide/icons/folder.svg",
            Self::ChevronRight => "ferroide/icons/chevron-right.svg",
            Self::ChevronDown => "ferroide/icons/chevron-down.svg",
            Self::ChevronUp => "ferroide/icons/chevron-up.svg",
            Self::Replace => "ferroide/icons/replace.svg",
            Self::Filter => "ferroide/icons/filter.svg",
            Self::More => "ferroide/icons/more.svg",
            Self::Download => "ferroide/icons/download.svg",
            Self::Ssh => "ferroide/icons/ssh.svg",
            Self::Plugin => "ferroide/icons/plugin.svg",
            Self::Close => "ferroide/icons/close.svg",
            Self::CollapseAll => "ferroide/icons/collapse-all.svg",
            Self::Error => "ferroide/icons/error.svg",
            Self::Project => "ferroide/icons/project.svg",
            Self::Warning => "ferroide/icons/warning.svg",
            Self::Hide => "ferroide/icons/hide.svg",
            Self::Settings => "ferroide/icons/settings.svg",
            Self::Search => "ferroide/icons/search.svg",
            Self::Run => "ferroide/icons/run.svg",
            Self::Problems => "ferroide/icons/problems.svg",
            Self::Terminal => "ferroide/icons/terminal.svg",
        }
    }

    /// Render this icon as an image; size it with `w`/`h`.
    pub fn img(self) -> Img {
        img(self.path())
    }
}

macro_rules! file_type_icons {
    ($($name:ident => $file:literal),* $(,)?) => {
        /// A platform default file-type icon.
        ///
        /// Rendered through `img`, which rasterizes the SVG with its real
        /// colors. The `Svg` element would flatten it into a monochrome mask.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub struct FileTypeIcon(&'static str);

        impl FileTypeIcon {
            /// Asset path served by the application asset source.
            pub const fn path(self) -> &'static str {
                self.0
            }

            /// Render this icon as an image; size it with `w`/`h`.
            pub fn img(self) -> Img {
                img(self.0)
            }
        }

        // The complete platform set is declared so plugins and future views
        // can reference any of it; not every icon is used by the core yet.
        #[allow(dead_code)]
        impl FileTypeIcon {
            $(pub const $name: Self =
                Self(concat!("ferroide/icons/file-types/", $file, ".svg"));)*
        }
    };
}

file_type_icons! {
    CSHARP => "Csharp",
    ACTION_SCRIPT => "actionScript",
    ADD_ANY => "addAny",
    ANY_TYPE => "anyType",
    ARCHIVE => "archive",
    ASPECT_J => "aspectJ",
    BAZEL => "bazel",
    BINARY_DATA => "binaryData",
    C => "c",
    CHANGED_FILE => "changedFile",
    CHANGED_FILES => "changedFiles",
    CONFIG => "config",
    CONTEXTS => "contexts",
    CONTEXTS_MODIFIER => "contextsModifier",
    CPP => "cpp",
    CSS => "css",
    CSV => "csv",
    DIAGRAM => "diagram",
    DOCKER => "docker",
    ECLIPSE => "eclipse",
    EDITOR_CONFIG => "editorConfig",
    FONT => "font",
    GITIGNORE => "gitignore",
    GRADLE => "gradle",
    GRAPHQL => "graphql",
    GROOVY => "groovy",
    H => "h",
    HPROF => "hprof",
    HTML => "html",
    HTTP => "http",
    I18N => "i18n",
    IDEA_MODULE => "ideaModule",
    IDL => "idl",
    IGNORED => "ignored",
    IMAGE => "image",
    JAVA => "java",
    JAVA_CLASS => "javaClass",
    JAVA_SCRIPT => "javaScript",
    JENKINS => "jenkins",
    JFR => "jfr",
    JSON => "json",
    JSON_SCHEMA => "jsonSchema",
    JSP => "jsp",
    JSPX => "jspx",
    JUPYTER => "jupyter",
    MANIFEST => "manifest",
    MARKDOWN => "markdown",
    MICROSOFT_WINDOWS => "microsoftWindows",
    MODIFIED => "modified",
    PATCH => "patch",
    PERL => "perl",
    PROPERTIES => "properties",
    REGEXP => "regexp",
    RST => "rst",
    SCRATCH => "scratch",
    SCRATCHES => "scratches",
    SHELL => "shell",
    SOURCE_MAP => "sourceMap",
    SQL => "sql",
    SWIFT_LANG => "swiftLang",
    TERRAFORM => "terraform",
    TEXT => "text",
    TOML => "toml",
    TYPE_SCRIPT => "typeScript",
    UI_FORM => "uiForm",
    UNKNOWN => "unknown",
    VUE => "vue",
    WSDL => "wsdl",
    XHTML => "xhtml",
    XML => "xml",
    XSD => "xsd",
    YAML => "yaml",
}
