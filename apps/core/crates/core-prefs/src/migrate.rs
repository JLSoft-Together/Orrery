use crate::doc::Doc;

pub const RENAMES_V1_TO_V2: &[(&str, &str)] = &[];
pub const DROPPED_IN_V2: &[&str] = &[];

fn rename(doc: &mut Doc, from: &str, to: &str) {
    if from == to || doc.values.contains_key(to) || doc.tombstones.contains_key(to) {
        return;
    }
    if let Some(v) = doc.values.remove(from) {
        doc.values.insert(to.to_owned(), v);
    }
    if let Some(t) = doc.tombstones.remove(from) {
        doc.tombstones.insert(to.to_owned(), t);
    }
    if let Some(r) = doc.revs.remove(from) {
        doc.revs.insert(to.to_owned(), r);
    }
}

pub fn migrate_with(mut doc: Doc, renames: &[(&str, &str)], dropped: &[&str], to_version: u32) -> Doc {
    for (from, to) in renames {
        rename(&mut doc, from, to);
    }
    for key in dropped {
        doc.values.remove(*key);
        doc.tombstones.remove(*key);
        doc.revs.remove(*key);
    }
    doc.version = to_version;
    doc
}

pub fn migrate_v1_to_v2(doc: Doc) -> Doc {
    migrate_with(doc, RENAMES_V1_TO_V2, DROPPED_IN_V2, 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::{apply, PrefOp};

    fn sample() -> Doc {
        let mut doc = Doc::default();
        let set = |k: &str, v: &str| PrefOp::Set { key: k.into(), value: v.into() };
        apply(&mut doc, &[set("ccm.next.railWidth", "300"), set("ccm.theme", "galaxy"), set("ccm.gone", "x"), set("ccm.next.motion", "on")], 1);
        apply(&mut doc, &[PrefOp::Remove { key: "ccm.gone".into() }, set("ccm.motion", "off")], 2);
        doc
    }

    #[test]
    fn the_v1_table_is_empty_and_keeps_every_key() {
        let before = sample();
        let after = migrate_v1_to_v2(before.clone());
        assert_eq!(after.version, 2);
        assert_eq!(after.values, before.values);
        assert_eq!(after.revs, before.revs);
        assert_eq!(after.tombstones, before.tombstones);
    }

    #[test]
    fn a_rename_moves_value_rev_and_tombstone_without_clobbering() {
        let before = sample();
        let renames = [("ccm.next.railWidth", "ccm.railWidth"), ("ccm.gone", "ccm.gone2"), ("ccm.next.motion", "ccm.motion")];
        let after = migrate_with(before.clone(), &renames, &[], 2);
        assert_eq!(after.values["ccm.railWidth"], "300");
        assert_eq!(after.revs["ccm.railWidth"], before.revs["ccm.next.railWidth"]);
        assert!(!after.values.contains_key("ccm.next.railWidth"));
        assert!(after.tombstones.contains_key("ccm.gone2"));
        assert_eq!(after.values["ccm.motion"], "off");
        assert_eq!(after.values["ccm.next.motion"], "on");
        assert_eq!(after.values.len(), before.values.len());
    }
}
