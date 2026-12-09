pub fn select(forms: usize, count: Option<i64>) -> usize {
    let Some(count) = count else { return 0 };
    let c = count.unsigned_abs();
    let idx = if forms == 2 {
        if c == 0 || c > 1 {
            1
        } else {
            0
        }
    } else {
        c.min(2) as usize
    };
    if idx < forms {
        idx
    } else {
        0
    }
}
