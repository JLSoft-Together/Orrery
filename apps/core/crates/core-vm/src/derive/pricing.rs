use core_store::extra::UsageBucket;
use serde::Serialize;

pub const PRICING_CHECKED_AT: &str = "2026-10-07";

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelPrice {
    pub input: f64,
    pub output: f64,
    pub cache_write5m: f64,
    pub cache_write1h: f64,
    pub cache_read: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fast_input: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fast_output: Option<f64>,
}

const fn p(input: f64, output: f64, cache_read: f64, fast: Option<(f64, f64)>) -> ModelPrice {
    let (fast_input, fast_output) = match fast {
        Some((i, o)) => (Some(i), Some(o)),
        None => (None, None),
    };
    ModelPrice { input, output, cache_write5m: input * 1.25, cache_write1h: input * 2.0, cache_read, fast_input, fast_output }
}

const PRICES: &[(&str, ModelPrice)] = &[
    ("claude-fable-5-1", p(10.0, 50.0, 0.25, None)),
    ("claude-mythos-5-1", p(10.0, 50.0, 0.25, None)),
    ("claude-fable-5", p(10.0, 50.0, 1.0, None)),
    ("claude-mythos-5", p(10.0, 50.0, 1.0, None)),
    ("claude-opus-5-5", p(4.0, 20.0, 0.2, Some((8.0, 40.0)))),
    ("claude-opus-5", p(5.0, 25.0, 0.5, Some((10.0, 50.0)))),
    ("claude-opus-4-8", p(5.0, 25.0, 0.5, Some((10.0, 50.0)))),
    ("claude-opus-4-7", p(5.0, 25.0, 0.5, None)),
    ("claude-opus-4-6", p(5.0, 25.0, 0.5, None)),
    ("claude-opus-4-5", p(5.0, 25.0, 0.5, None)),
    ("claude-opus-4-1", p(15.0, 75.0, 1.5, None)),
    ("claude-opus-4", p(15.0, 75.0, 1.5, None)),
    ("claude-sonnet-5-5", p(2.0, 10.0, 0.2, None)),
    ("claude-sonnet-5", p(2.0, 10.0, 0.2, None)),
    ("claude-sonnet-4-6", p(3.0, 15.0, 0.3, None)),
    ("claude-sonnet-4-5", p(3.0, 15.0, 0.3, None)),
    ("claude-sonnet-4", p(3.0, 15.0, 0.3, None)),
    ("claude-haiku-4-5", p(1.0, 5.0, 0.1, None)),
    ("claude-3-5-haiku", p(0.8, 4.0, 0.08, None)),
];

pub fn price_of(model: &str) -> Option<&'static ModelPrice> {
    let id = model.to_lowercase();
    PRICES.iter().find_map(|(prefix, price)| {
        let hit = id == *prefix || id.strip_prefix(prefix).is_some_and(|rest| rest.starts_with('-') || rest.starts_with('['));
        hit.then_some(price)
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tokens {
    pub input: f64,
    pub output: f64,
    pub cache_write5m: f64,
    pub cache_write1h: f64,
    pub cache_read: f64,
}

impl From<&UsageBucket> for Tokens {
    fn from(b: &UsageBucket) -> Tokens {
        Tokens {
            input: b.input as f64,
            output: b.output as f64,
            cache_write5m: b.cache_write5m as f64,
            cache_write1h: b.cache_write1h as f64,
            cache_read: b.cache_read as f64,
        }
    }
}

pub fn estimate_cost(t: &Tokens, model: &str, fast: bool) -> Option<f64> {
    let price = price_of(model)?;
    let factor = match price.fast_input {
        Some(fi) if fast && fi != 0.0 => fi / price.input,
        _ => 1.0,
    };
    let output = match price.fast_output {
        Some(fo) if fast && fo != 0.0 => fo,
        _ => price.output,
    };
    Some(
        (t.input * price.input * factor
            + t.cache_write5m * price.cache_write5m * factor
            + t.cache_write1h * price.cache_write1h * factor
            + t.cache_read * price.cache_read * factor
            + t.output * output)
            / 1_000_000.0,
    )
}

pub fn bucket_cost(b: &UsageBucket) -> Option<f64> {
    estimate_cost(&Tokens::from(b), &b.model, b.fast == Some(true))
}
