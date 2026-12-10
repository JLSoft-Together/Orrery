pub fn reason_name(r: i32) -> &'static str {
    match r {
        0 => "PROGRAMMATIC",
        1 => "NEXT",
        2 => "PREVIOUS",
        _ => "?",
    }
}

pub struct TabCycle {
    pub native_saw_tab: bool,
    pub web_active: String,
    pub web_typed: String,
    pub tabs_to_leave: Option<usize>,
    pub out_reason: Option<i32>,
    pub native_typed: String,
}

impl TabCycle {
    pub fn into_web_ok(&self, expect_id: &str, typed: &str) -> bool {
        self.native_saw_tab && self.web_active == expect_id && self.web_typed == typed
    }

    pub fn out_ok(&self, typed: &str) -> bool {
        self.out_reason == Some(1) && self.native_typed == typed
    }

    pub fn label(&self, expect_id: &str, a: &str, b: &str) -> &'static str {
        match (self.into_web_ok(expect_id, a), self.out_ok(b)) {
            (true, true) => "dat",
            (false, false) => "khong dat",
            _ => "mot phan",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cyc(saw: bool, active: &str, typed: &str, reason: Option<i32>, native: &str) -> TabCycle {
        TabCycle { native_saw_tab: saw, web_active: active.into(), web_typed: typed.into(), tabs_to_leave: Some(2), out_reason: reason, native_typed: native.into() }
    }

    #[test]
    fn full_cycle_passes() {
        assert_eq!(cyc(true, "f", "tt", Some(1), "zz").label("f", "tt", "zz"), "dat");
    }

    #[test]
    fn missing_native_tab_or_wrong_reason() {
        assert_eq!(cyc(false, "f", "tt", Some(1), "zz").label("f", "tt", "zz"), "mot phan");
        assert_eq!(cyc(true, "f", "tt", Some(2), "zz").label("f", "tt", "zz"), "mot phan");
        assert_eq!(cyc(true, "BODY", "", None, "").label("f", "tt", "zz"), "khong dat");
    }

    #[test]
    fn reason_names() {
        assert_eq!(reason_name(1), "NEXT");
        assert_eq!(reason_name(2), "PREVIOUS");
        assert_eq!(reason_name(9), "?");
    }
}
