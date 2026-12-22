//! Official nsh-icon / Lucide icons shared by the native workbench.
use nsh_core::element::Svg;
use nsh_core::prelude::*;
use nsh_icon_lucide::Lucide;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum Icon {
    Home,
    Globe,
    File,
    Clipboard,
    Pencil,
    Sample,
    Compare,
    Copy,
    Download,
    Lines,
    Expand,
    Collapse,
    PanelLeft,
    Plus,
    Close,
    Settings,
    Text,
    Tree,
    Split,
    Check,
    ChevronUp,
    ChevronDown,
}

impl Icon {
    pub const fn glyph(self) -> nsh_icon::Icon {
        match self {
            Self::Home => Lucide::House,
            Self::Globe => Lucide::Globe,
            Self::File => Lucide::FileBraces,
            Self::Clipboard => Lucide::Clipboard,
            Self::Pencil => Lucide::Pencil,
            Self::Sample => Lucide::Braces,
            Self::Compare => Lucide::GitCompare,
            Self::Copy => Lucide::Copy,
            Self::Download => Lucide::Download,
            Self::Lines => Lucide::ListOrdered,
            Self::Expand => Lucide::ChevronsUpDown,
            Self::Collapse => Lucide::ChevronsDownUp,
            Self::PanelLeft => Lucide::PanelLeft,
            Self::Plus => Lucide::Plus,
            Self::Close => Lucide::X,
            Self::Settings => Lucide::Settings,
            Self::Text => Lucide::FileText,
            Self::Tree => Lucide::ListTree,
            Self::Split => Lucide::Columns2,
            Self::Check => Lucide::Check,
            Self::ChevronUp => Lucide::ChevronUp,
            Self::ChevronDown => Lucide::ChevronDown,
        }
    }
}

pub fn icon(kind: Icon) -> Svg {
    nsh_icon::icon(kind.glyph()).text_color(super::chrome::foreground)
}

pub fn json_type(typ: crate::json_model::JsonType) -> nsh_icon::Icon {
    use crate::json_model::JsonType::*;
    match typ {
        Object => Lucide::Braces,
        Array => Lucide::Brackets,
        String => Lucide::Quote,
        Number => Lucide::Hash,
        Bool => Lucide::ToggleLeft,
        Null => Lucide::CircleOff,
    }
}

pub fn source(kind: crate::document::SourceKind) -> Icon {
    use crate::document::SourceKind;
    match kind {
        SourceKind::Url => Icon::Globe,
        SourceKind::File => Icon::File,
        SourceKind::Clipboard => Icon::Clipboard,
        SourceKind::Manual => Icon::Pencil,
        SourceKind::Sample => Icon::Sample,
    }
}
