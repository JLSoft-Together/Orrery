mod latin0;
mod latin1;

pub(super) fn find(c: char) -> Option<(&'static str, u32)> {
    let table = if c < latin1::LATIN1[0].0 { latin0::LATIN0 } else { latin1::LATIN1 };
    table.binary_search_by(|(k, _, _)| k.cmp(&c)).ok().map(|i| (table[i].1, table[i].2))
}
