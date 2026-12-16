mod base0;
mod base1;
mod base2;
mod base3;
mod base4;
mod base5;
mod marks0;

pub(super) const MARKS: &[(u32, u32)] = marks0::MARKS0;

const BASE_CHUNKS: [&[(u32, &str)]; 6] =
    [base0::BASE0, base1::BASE1, base2::BASE2, base3::BASE3, base4::BASE4, base5::BASE5];

pub(super) fn base_of(cp: u32) -> Option<&'static str> {
    let i = BASE_CHUNKS.partition_point(|c| c[0].0 <= cp);
    let chunk = BASE_CHUNKS.get(i.checked_sub(1)?)?;
    chunk.binary_search_by_key(&cp, |&(k, _)| k).ok().map(|j| chunk[j].1)
}
