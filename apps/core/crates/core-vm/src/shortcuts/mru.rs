pub fn mru_order<S: AsRef<str>>(keys: &[S], current: Option<&str>, stamp: impl Fn(&str) -> f64) -> Vec<String> {
    let mut rows: Vec<(usize, f64, &str)> = keys
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let k = k.as_ref();
            (i, if Some(k) == current { f64::INFINITY } else { stamp(k) }, k)
        })
        .collect();
    rows.sort_by(|a, b| {
        if a.1 == b.1 {
            a.0.cmp(&b.0)
        } else {
            b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)
        }
    });
    rows.into_iter().map(|r| r.2.to_string()).collect()
}

pub fn mru_start(n: i64, step: i64) -> i64 {
    if step > 0 {
        1
    } else {
        n - 1
    }
}

pub fn mru_step(index: i64, step: i64, n: i64) -> i64 {
    if n == 0 {
        return 0;
    }
    (index + step).rem_euclid(n)
}
