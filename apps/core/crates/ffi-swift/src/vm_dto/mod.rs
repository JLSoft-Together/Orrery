macro_rules! word {
    ($e:expr) => {
        match serde_json::to_value($e) {
            Ok(serde_json::Value::String(s)) => s,
            _ => String::new(),
        }
    };
}

mod frame;
mod header;
mod inbox;
mod rail;
mod usage;

pub use frame::*;
pub use header::*;
pub use inbox::*;
pub use rail::*;
pub use usage::*;

#[cfg(test)]
mod tests {
    use super::*;
    use host_core::facade::{HeaderSlice, RailState};

    #[test]
    fn words_follow_the_wire_names() {
        assert_eq!(word!(&RailState::Asked), "asked");
        let h = HeaderDto::from(&HeaderSlice { needs: 2, ..HeaderSlice::default() });
        assert_eq!((h.needs, h.worst.is_none()), (2, true));
    }
}
