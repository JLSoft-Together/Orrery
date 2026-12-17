use host_core::facade::{HeaderSlice, LimitRisk, WorstLimit};

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct WorstLimitDto {
    pub provider: String,
    pub key: String,
    pub left: i64,
    pub level: String,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LimitRiskDto {
    pub provider: String,
    pub key: String,
    pub full_at_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct HeaderDto {
    pub needs: u32,
    pub running: u32,
    pub idle: u32,
    pub ended: u32,
    pub worst: Option<WorstLimitDto>,
    pub worst_stale: bool,
    pub risk: Option<LimitRiskDto>,
}

impl From<&WorstLimit> for WorstLimitDto {
    fn from(w: &WorstLimit) -> Self {
        WorstLimitDto { provider: word!(&w.provider), key: word!(&w.key), left: w.left, level: word!(&w.level) }
    }
}

impl From<&LimitRisk> for LimitRiskDto {
    fn from(r: &LimitRisk) -> Self {
        LimitRiskDto { provider: word!(&r.provider), key: word!(&r.key), full_at_ms: r.full_at_ms }
    }
}

impl From<&HeaderSlice> for HeaderDto {
    fn from(h: &HeaderSlice) -> Self {
        HeaderDto {
            needs: h.needs,
            running: h.running,
            idle: h.idle,
            ended: h.ended,
            worst: h.worst.as_ref().map(WorstLimitDto::from),
            worst_stale: h.worst_stale,
            risk: h.risk.as_ref().map(LimitRiskDto::from),
        }
    }
}
