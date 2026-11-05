//! View expressions with the mistakes authors make, one screen each: what they see is pinned
//! in ../view-errors.stderr (tests/view_errors.rs builds this crate).

uniffi::setup_scaffolding!();

/// An `if` on a number.
mod if_on_a_number {
    twinui::screen! {
        pub struct IfOnANumber { contacts: Vec<String> }
        view { Column { if contacts.len() { Text("some") } } }
    }
}

/// Text of a bool.
mod text_of_a_bool {
    twinui::screen! {
        pub struct TextOfABool { editing: Option<String> }
        view { Column { Text(editing.is_some()) } }
    }
}

/// A method that isn't there.
mod unknown_method {
    twinui::screen! {
        pub struct UnknownMethod { editing: Option<String> }
        view { Column { if editing.is_sme() { Text("editing") } } }
    }
}

/// A field that isn't there (twinui's own error, with its guess).
mod unknown_field {
    twinui::screen! {
        pub struct UnknownField { contacts: Vec<String> }
        view { Column { if !contcts.is_empty() { Text("some") } } }
    }
}

/// A closure and a block (decision D10a: the logic goes in a `fn`).
mod closure_and_block {
    twinui::screen! {
        pub struct ClosureAndBlock { steps: Vec<Step> }
        pub struct Step { pub checked: bool }
        view {
            Column {
                Text(format!("{} done", steps.iter().filter(|s| s.checked).count()))
                Text({ let n = steps.len(); n })
            }
        }
    }
}

/// A number attribute given something that isn't one.
mod not_a_number {
    twinui::screen! {
        pub struct NotANumber { name: String }
        view { Column { Progress(name.len() > 3) } }
    }
}
