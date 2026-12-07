//! A screen's list as the native stores last saw it, so a change sends them only the rows that
//! changed (a splice) instead of the whole list. The generated model keeps one [`Shadow`] per
//! `Vec` field the view shows.
//!
//! After each change [`Shadow::sync`] compares the list with its copy row by row (`==`, no
//! clone) and clones only the rows that differ. A store asks [`Shadow::patch`] for what takes
//! its version to the current one: the last change's splices, or the whole list if it fell
//! further behind (another thread changed the list twice before it read).

use std::ops::Range;

/// Replace `remove` items at `at` with the next `insert` items of the patch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Splice {
    pub at: u32,
    pub remove: u32,
    pub insert: u32,
}

/// What takes a store from its version to `version`. `reset`: replace everything with `items`.
#[derive(Debug, PartialEq)]
pub struct Patch<T> {
    pub version: u64,
    pub reset: bool,
    pub splices: Vec<Splice>,
    /// The inserted items, splice after splice.
    pub items: Vec<T>,
}

pub struct Shadow<T> {
    copy: Vec<T>,
    version: u64,
    /// The last change: from which version, and its splices (None: it replaced everything).
    last: Option<(u64, Vec<Splice>)>,
}

impl<T: Clone + PartialEq> Shadow<T> {
    pub fn new(current: &[T]) -> Self {
        Self { copy: current.to_vec(), version: 1, last: None }
    }

    /// After a change: whether the list differs from the copy (the copy then follows it).
    pub fn sync(&mut self, current: &[T]) -> bool {
        let splices = diff(&self.copy, current);
        if splices.is_empty() {
            return false;
        }
        // Back to front, so earlier splices' positions hold.
        for (old, new) in splices.iter().rev() {
            self.copy.splice(old.clone(), current[new.clone()].iter().cloned());
        }
        let splices: Vec<Splice> = splices
            .into_iter()
            .map(|(old, new)| Splice { at: new.start as u32, remove: old.len() as u32, insert: new.len() as u32 })
            .collect();
        // Every row changed (a new list): the stores take it whole, rather than splice it in.
        let whole = matches!(&splices[..], [s] if s.insert as usize == current.len());
        self.last = (!whole).then_some((self.version, splices));
        self.version += 1;
        true
    }

    /// What a store at version `have` (0: nothing yet) applies to be current.
    pub fn patch(&self, have: u64) -> Patch<T> {
        match &self.last {
            _ if have == self.version => Patch { version: self.version, reset: false, splices: Vec::new(), items: Vec::new() },
            Some((from, splices)) if *from == have => {
                let items = splices.iter().flat_map(|s| &self.copy[s.at as usize..(s.at + s.insert) as usize]).cloned().collect();
                Patch { version: self.version, reset: false, splices: splices.clone(), items }
            }
            _ => Patch { version: self.version, reset: true, splices: Vec::new(), items: self.copy.clone() },
        }
    }

    /// The list as the stores see it.
    pub fn items(&self) -> &[T] {
        &self.copy
    }
}

/// Which ranges of `old` became which ranges of `new`, in order (each `new` range is where its
/// splice lands once the earlier ones are applied). Same length: each run of changed rows (a
/// toggle, a tick: one row). Otherwise one splice between the common start and end (an append,
/// an insert, a removal).
fn diff<T: PartialEq>(old: &[T], new: &[T]) -> Vec<(Range<usize>, Range<usize>)> {
    if old.len() == new.len() {
        let mut runs = Vec::new();
        let mut i = 0;
        while i < old.len() {
            if old[i] == new[i] {
                i += 1;
                continue;
            }
            let start = i;
            while i < old.len() && old[i] != new[i] {
                i += 1;
            }
            runs.push((start..i, start..i));
        }
        return runs;
    }
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let room = old.len().min(new.len()) - prefix;
    let suffix = old.iter().rev().zip(new.iter().rev()).take(room).take_while(|(a, b)| a == b).count();
    vec![(prefix..old.len() - suffix, prefix..new.len() - suffix)]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A store's copy after applying `patch`.
    fn apply(mut have: Vec<u32>, patch: Patch<u32>) -> Vec<u32> {
        if patch.reset {
            return patch.items;
        }
        let mut items = patch.items.into_iter();
        for s in patch.splices {
            let insert: Vec<u32> = items.by_ref().take(s.insert as usize).collect();
            have.splice(s.at as usize..(s.at + s.remove) as usize, insert);
        }
        have
    }

    fn change(before: Vec<u32>, after: Vec<u32>) -> Patch<u32> {
        let mut shadow = Shadow::new(&before);
        assert_eq!(shadow.sync(&after), before != after);
        let patch = shadow.patch(1);
        assert_eq!(apply(before, shadow.patch(1)), after);
        assert_eq!(shadow.items(), &after[..]);
        patch
    }

    #[test]
    fn one_row_changed_sends_one_row() {
        let patch = change(vec![1, 2, 3, 4], vec![1, 9, 3, 4]);
        assert_eq!(patch.splices, [Splice { at: 1, remove: 1, insert: 1 }]);
        assert_eq!(patch.items, [9]);
    }

    #[test]
    fn scattered_changes_send_each_run() {
        let patch = change(vec![1, 2, 3, 4, 5, 6], vec![0, 2, 3, 8, 9, 6]);
        assert_eq!(patch.splices, [Splice { at: 0, remove: 1, insert: 1 }, Splice { at: 3, remove: 2, insert: 2 }]);
        assert_eq!(patch.items, [0, 8, 9]);
    }

    #[test]
    fn appends_inserts_and_removals_are_one_splice() {
        assert_eq!(change(vec![1, 2, 3], vec![1, 2, 3, 4]).splices, [Splice { at: 3, remove: 0, insert: 1 }]);
        assert_eq!(change(vec![1, 2, 3], vec![0, 1, 2, 3]).splices, [Splice { at: 0, remove: 0, insert: 1 }]);
        assert_eq!(change(vec![1, 2, 3], vec![1, 3]).splices, [Splice { at: 1, remove: 1, insert: 0 }]);
        // Repeats: the common start and end don't overlap.
        assert_eq!(change(vec![1, 1], vec![1, 1, 1]).splices, [Splice { at: 2, remove: 0, insert: 1 }]);
        // Emptied or filled from empty: every row changed, so it's sent whole.
        assert!(change(vec![1, 2], vec![]).reset);
        assert_eq!(change(vec![], vec![5, 6]).items, [5, 6]);
    }

    #[test]
    fn a_new_list_is_sent_whole() {
        let mut shadow = Shadow::new(&[1, 2, 3]);
        shadow.sync(&[4, 5, 6]);
        assert_eq!(shadow.patch(1), Patch { version: 2, reset: true, splices: vec![], items: vec![4, 5, 6] });
        shadow.sync(&[7]);
        assert!(shadow.patch(2).reset);
    }

    #[test]
    fn nothing_changed_is_nothing() {
        let mut shadow = Shadow::new(&[1, 2]);
        assert!(!shadow.sync(&[1, 2]));
        assert_eq!(shadow.patch(1), Patch { version: 1, reset: false, splices: vec![], items: vec![] });
    }

    #[test]
    fn a_store_behind_by_more_than_one_change_gets_everything() {
        let mut shadow = Shadow::new(&[1, 2]);
        shadow.sync(&[1, 3]);
        shadow.sync(&[1, 3, 4]);
        assert_eq!(shadow.patch(1), Patch { version: 3, reset: true, splices: vec![], items: vec![1, 3, 4] });
        assert_eq!(shadow.patch(2).splices, [Splice { at: 2, remove: 0, insert: 1 }]);
        // A new store (version 0) starts from everything.
        assert!(shadow.patch(0).reset);
    }
}
