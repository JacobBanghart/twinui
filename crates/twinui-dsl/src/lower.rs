//! Between the checker and the emitters: what a view means, with each decision made once. The
//! checker says what was written; kotlin.rs and swift.rs print what's here, so they can't come
//! to different answers.

use crate::check::Modifiers;

/// What an element sits in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Parent {
    Root,
    Column,
    Row,
    /// In a Box: what fills takes its width, and nothing takes a share of it.
    Box,
    /// In a Flow: each child at its natural size.
    Flow,
}

/// What an element takes of the space it's given (decision D9d).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fill {
    /// Its natural size.
    Natural,
    /// All the width.
    Width,
    /// A share of what's free along a Row or a Column.
    Share,
    /// All the width, and a share of what's free of the height.
    Rest,
    /// The width and the height.
    All,
}

/// What an element that says `fill` (or doesn't) takes in `parent`.
pub fn fill(parent: Parent, style: &Modifiers) -> Fill {
    match parent {
        _ if !style.fill => Fill::Natural,
        Parent::Flow => Fill::Natural,
        Parent::Row => Fill::Share,
        Parent::Root | Parent::Column | Parent::Box => Fill::Width,
    }
}

/// What a Scroll or a List takes in `parent`: it has no size of its own.
pub fn scroll_fill(parent: Parent) -> Fill {
    match parent {
        Parent::Root | Parent::Box => Fill::All,
        Parent::Column => Fill::Rest,
        Parent::Row => Fill::Share,
        Parent::Flow => Fill::Natural,
    }
}

/// What a Spacer takes in `parent`: what's free, where anything shares it out.
pub fn spacer_fill(parent: Parent) -> Fill {
    match parent {
        Parent::Column | Parent::Row => Fill::Share,
        Parent::Root | Parent::Box | Parent::Flow => Fill::Natural,
    }
}
