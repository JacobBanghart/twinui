//! A big list's changes reach the stores as splices: what changed, not the whole list.

use biglist::{BigListModel, BigListRowsPatch};

/// A store's copy after a patch, as the generated Kotlin and Swift apply it.
fn apply(mut have: Vec<String>, patch: BigListRowsPatch) -> Vec<String> {
    let mut items = patch.items.into_iter().map(|r| r.id);
    if patch.reset {
        return items.collect();
    }
    for s in patch.splices {
        let insert: Vec<String> = items.by_ref().take(s.insert as usize).collect();
        have.splice(s.at as usize..(s.at + s.remove) as usize, insert);
    }
    have
}

fn ids(model: &BigListModel) -> Vec<String> {
    model.rows().into_iter().map(|r| r.id).collect()
}

#[test]
fn a_store_follows_the_list_one_splice_at_a_time() {
    let model = BigListModel::new();
    let first = model.rows_patch(0);
    let (mut have, mut version) = (apply(Vec::new(), first), 1);
    assert!(have.is_empty());

    model.load_1k();
    let patch = model.rows_patch(version);
    assert_eq!(patch.items.len(), 1_000);
    version = patch.version;
    have = apply(have, patch);

    // One row toggled: one row crosses.
    model.toggle(500);
    let patch = model.rows_patch(version);
    assert_eq!((patch.splices.len(), patch.items.len()), (1, 1));
    assert_eq!((patch.splices[0].at, patch.splices[0].remove), (500, 1));
    assert!(patch.items[0].done);
    version = patch.version;
    have = apply(have, patch);

    model.append();
    let patch = model.rows_patch(version);
    assert_eq!((patch.splices[0].at, patch.splices[0].remove, patch.items.len()), (1_000, 0, 1));
    version = patch.version;
    have = apply(have, patch);
    assert_eq!(have, ids(&model));

    // Behind by two changes: the whole list.
    model.append();
    model.toggle(0);
    let patch = model.rows_patch(version);
    assert!(patch.reset);
    assert_eq!(apply(have, patch), ids(&model));
}

#[test]
fn changing_something_else_leaves_the_list_alone() {
    let model = BigListModel::new();
    model.load_100();
    let version = model.rows_patch(0).version;
    model.other();
    let patch = model.rows_patch(version);
    assert_eq!((patch.version, patch.splices.len(), patch.items.len()), (version, 0, 0));
}
