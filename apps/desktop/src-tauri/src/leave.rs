//! Leaving a document with edits that are only in memory (ADR 0093): a plain JSON document's
//! records stay in memory until it is saved as a package (ADR 0090), so closing the window,
//! quitting (⌘Q) or opening another document first asks: save as a package, do not save, or
//! cancel. A package saves every record as it is accepted and never asks. This is the rule
//! only; the shell asks with a native alert.

use std::path::PathBuf;

/// What the user is about to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Leaving {
    /// Close the window: the app goes with its last window.
    Close,
    /// Quit the app.
    Quit,
    /// Open another document (or the same one again, with more assets) in its place.
    Open(PathBuf, Vec<PathBuf>),
}

/// The alert's answers, in its buttons' order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Save as a package first; then go on.
    Save,
    /// Go on: the edits are dropped, the JSON file stays as it was.
    Discard,
    /// Stay.
    Cancel,
}

/// What happens next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    /// Do it now.
    Go(Leaving),
    /// Ask where the package goes, then do it once the package is saved; a cancelled save
    /// panel stays.
    SaveThen(Leaving),
    /// Nothing.
    Stay,
}

/// The question, when there is one: how many edits are in memory only. `None` for a package
/// or a document without edits.
#[must_use]
pub fn question(in_package: bool, edits: usize) -> Option<String> {
    (!in_package && edits > 0).then(|| {
        let what = if edits == 1 {
            "1 düzenleme".to_owned()
        } else {
            format!("{edits} düzenleme")
        };
        format!(
            "{what} yalnızca bellekte. Paket olarak kaydedilmezse gider; .json dosyası değişmez."
        )
    })
}

/// What an answer to the question leads to.
#[must_use]
pub fn after(answer: Answer, leaving: Leaving) -> Next {
    match answer {
        Answer::Save => Next::SaveThen(leaving),
        Answer::Discard => Next::Go(leaving),
        Answer::Cancel => Next::Stay,
    }
}

/// The alert's three buttons, in order: the first is the default (↵), the last is esc's.
pub const BUTTONS: [&str; 3] = ["Paket olarak kaydet…", "Kaydetme", "Vazgeç"];

/// The answer of the alert's button at `index` (`NSAlertFirstButtonReturn` is 0); an unknown
/// one stays.
#[must_use]
pub fn answer_of(index: isize) -> Answer {
    match index {
        0 => Answer::Save,
        1 => Answer::Discard,
        _ => Answer::Cancel,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_edits_in_memory_are_asked_about() {
        assert_eq!(question(true, 12), None, "a package saved them already");
        assert_eq!(question(false, 0), None, "nothing to lose");
        let one = question(false, 1).unwrap();
        assert!(one.starts_with("1 düzenleme yalnızca bellekte"), "{one}");
        assert!(question(false, 3).unwrap().starts_with("3 düzenleme"));
    }

    #[test]
    fn each_answer_leads_where_its_button_says() {
        let open = Leaving::Open("/x/b.json".into(), Vec::new());
        assert_eq!(
            after(Answer::Save, Leaving::Quit),
            Next::SaveThen(Leaving::Quit)
        );
        assert_eq!(after(Answer::Discard, open.clone()), Next::Go(open));
        assert_eq!(after(Answer::Cancel, Leaving::Close), Next::Stay);
        assert_eq!(answer_of(0), Answer::Save);
        assert_eq!(answer_of(1), Answer::Discard);
        assert_eq!(answer_of(2), Answer::Cancel);
        assert_eq!(answer_of(-1), Answer::Cancel);
        assert_eq!(BUTTONS[2], "Vazgeç");
    }
}
