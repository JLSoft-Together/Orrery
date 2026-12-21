use std::collections::HashMap;

use host_core::facade::{Aggregate, DayRow, GroupRow, PreviousWindow, ProjectRow, SeriesValues, UsageView};

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AggregateDto {
    pub messages: u64,
    pub input: u64,
    pub output: u64,
    pub cache_write: u64,
    pub cache_read: u64,
    pub cost: f64,
    pub unpriced: u64,
}

impl From<&Aggregate> for AggregateDto {
    fn from(a: &Aggregate) -> Self {
        AggregateDto { messages: a.messages, input: a.input, output: a.output, cache_write: a.cache_write, cache_read: a.cache_read, cost: a.cost, unpriced: a.unpriced }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SeriesDto {
    pub input: f64,
    pub output: f64,
    pub cache_write: f64,
    pub cache_read: f64,
}

impl From<&SeriesValues> for SeriesDto {
    fn from(s: &SeriesValues) -> Self {
        SeriesDto { input: s.input, output: s.output, cache_write: s.cache_write, cache_read: s.cache_read }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DayRowDto {
    pub day: String,
    pub values: SeriesDto,
    pub total: f64,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct GroupRowDto {
    pub id: String,
    pub value: f64,
    pub agg: AggregateDto,
}

impl From<&GroupRow> for GroupRowDto {
    fn from(g: &GroupRow) -> Self {
        GroupRowDto { id: g.id.clone(), value: g.value, agg: (&g.agg).into() }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ProjectRowDto {
    pub id: String,
    pub folders: u32,
    pub drive: String,
    pub volume: u64,
    pub value: f64,
    pub models: u32,
    pub active_days: u32,
    pub last_day: String,
    pub agg: AggregateDto,
}

impl From<&ProjectRow> for ProjectRowDto {
    fn from(p: &ProjectRow) -> Self {
        ProjectRowDto {
            id: p.id.clone(),
            folders: p.folders as u32,
            drive: p.drive.clone(),
            volume: p.tokens,
            value: p.value,
            models: p.models as u32,
            active_days: p.active_days as u32,
            last_day: p.last_day.clone(),
            agg: (&p.agg).into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PreviousDto {
    pub from: String,
    pub to: String,
    pub totals: AggregateDto,
    pub value: f64,
}

impl From<&PreviousWindow> for PreviousDto {
    fn from(p: &PreviousWindow) -> Self {
        PreviousDto { from: p.from.clone(), to: p.to.clone(), totals: (&p.totals).into(), value: p.value }
    }
}

impl From<&DayRow> for DayRowDto {
    fn from(d: &DayRow) -> Self {
        DayRowDto { day: d.day.clone(), values: (&d.values).into(), total: d.total }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct UsageViewDto {
    pub models: Vec<String>,
    pub projects: Vec<String>,
    pub model_slots: HashMap<String, u32>,
    pub start_day: String,
    pub selected_day: Option<String>,
    pub filtered: Vec<String>,
    pub visible_series: Vec<String>,
    pub totals: AggregateDto,
    pub series_totals: SeriesDto,
    pub hero_total: f64,
    pub previous: Option<PreviousDto>,
    pub daily: Vec<DayRowDto>,
    pub daily_average: Option<f64>,
    pub by_model: Vec<GroupRowDto>,
    pub by_project: Vec<GroupRowDto>,
    pub top_projects: Vec<GroupRowDto>,
    pub project_rows: Vec<ProjectRowDto>,
    pub today_cost: f64,
    pub today_volume: u64,
    pub today_unpriced: bool,
}

impl From<&UsageView> for UsageViewDto {
    fn from(u: &UsageView) -> Self {
        UsageViewDto {
            models: u.models.clone(),
            projects: u.projects.clone(),
            model_slots: u.model_slot.iter().map(|(k, v)| (k.clone(), v.map_or(0, |n| n as u32))).collect(),
            start_day: u.start_day.clone(),
            selected_day: u.selected_day.clone(),
            filtered: u.filtered.clone(),
            visible_series: u.visible_series.iter().map(|x| word!(x)).collect(),
            totals: (&u.totals).into(),
            series_totals: (&u.series_totals).into(),
            hero_total: u.hero_total,
            previous: u.previous.as_ref().map(PreviousDto::from),
            daily: u.daily.iter().map(DayRowDto::from).collect(),
            daily_average: u.daily_average,
            by_model: u.by_model.iter().map(GroupRowDto::from).collect(),
            by_project: u.by_project.iter().map(GroupRowDto::from).collect(),
            top_projects: u.top_projects.iter().map(GroupRowDto::from).collect(),
            project_rows: u.project_rows.iter().map(ProjectRowDto::from).collect(),
            today_cost: u.today_cost,
            today_volume: u.today_tokens,
            today_unpriced: u.today_unpriced,
        }
    }
}
