use core_vm::chart::{self, ChartGeom, ChartSpec, GaugeLevel, Kind, Pad, Pt, Rect};
use core_vm::markdown::{self, Item, MdBlock, Span};
use core_vm::qr;

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct QrRunDto {
    pub x: u32,
    pub y: u32,
    pub len: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct QrMatrixDto {
    pub width: u32,
    pub version: u32,
    pub runs: Vec<QrRunDto>,
    pub rows_hex: Vec<String>,
}

#[uniffi::export]
pub fn kit_qr_matrix(text: String) -> Option<QrMatrixDto> {
    let m = qr::matrix(&text)?;
    Some(QrMatrixDto {
        width: m.width as u32,
        version: m.version() as u32,
        runs: m.runs().into_iter().map(|r| QrRunDto { x: r.x as u32, y: r.y as u32, len: r.len as u32 }).collect(),
        rows_hex: m.rows_hex(),
    })
}

#[uniffi::export]
pub fn kit_qr_quiet_size(width: u32, module: f32, quiet: u32) -> f32 {
    qr::quiet_size(width as usize, module, quiet as usize)
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct MdSpanDto {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub href: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct MdItemDto {
    pub marker: String,
    pub spans: Vec<MdSpanDto>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum MdBlockDto {
    Heading { level: u32, scale: f64, spans: Vec<MdSpanDto> },
    Para { spans: Vec<MdSpanDto> },
    Code { lang: String, lines: Vec<String> },
    List { items: Vec<MdItemDto> },
    Quote { spans: Vec<MdSpanDto> },
    Rule,
    Table { head: Vec<Vec<MdSpanDto>>, rows: Vec<Vec<Vec<MdSpanDto>>>, weights: Vec<f64> },
}

impl From<&Span> for MdSpanDto {
    fn from(s: &Span) -> Self {
        MdSpanDto { text: s.text.clone(), bold: s.bold, italic: s.italic, code: s.code, href: s.href.clone() }
    }
}

fn spans(v: &[Span]) -> Vec<MdSpanDto> {
    v.iter().map(MdSpanDto::from).collect()
}

fn item(i: &Item) -> MdItemDto {
    MdItemDto { marker: i.marker.clone(), spans: spans(&i.spans) }
}

impl From<&MdBlock> for MdBlockDto {
    fn from(b: &MdBlock) -> Self {
        match b {
            MdBlock::Heading { level, scale, spans: s } => MdBlockDto::Heading { level: *level as u32, scale: *scale, spans: spans(s) },
            MdBlock::Para { spans: s } => MdBlockDto::Para { spans: spans(s) },
            MdBlock::Code { lang, lines } => MdBlockDto::Code { lang: lang.clone(), lines: lines.clone() },
            MdBlock::List { items } => MdBlockDto::List { items: items.iter().map(item).collect() },
            MdBlock::Quote { spans: s } => MdBlockDto::Quote { spans: spans(s) },
            MdBlock::Rule => MdBlockDto::Rule,
            MdBlock::Table { head, rows, weights } => MdBlockDto::Table {
                head: head.iter().map(|c| spans(c)).collect(),
                rows: rows.iter().map(|r| r.iter().map(|c| spans(c)).collect()).collect(),
                weights: weights.clone(),
            },
        }
    }
}

#[uniffi::export]
pub fn kit_markdown_layout(src: String) -> Vec<MdBlockDto> {
    markdown::layout(&src).iter().map(MdBlockDto::from).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum ChartKindDto {
    Line,
    Area,
    Bar,
}

impl From<ChartKindDto> for Kind {
    fn from(k: ChartKindDto) -> Self {
        match k {
            ChartKindDto::Line => Kind::Line,
            ChartKindDto::Area => Kind::Area,
            ChartKindDto::Bar => Kind::Bar,
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ChartSpecDto {
    pub width: f64,
    pub height: f64,
    pub pad_left: f64,
    pub pad_right: f64,
    pub pad_top: f64,
    pub pad_bottom: f64,
    pub kind: ChartKindDto,
    pub stacked: bool,
    pub y_ticks: u32,
    pub max_x_labels: u32,
    pub categories: Vec<String>,
    pub series: Vec<Vec<f64>>,
}

impl From<ChartSpecDto> for ChartSpec {
    fn from(s: ChartSpecDto) -> Self {
        ChartSpec {
            width: s.width,
            height: s.height,
            pad: Pad { left: s.pad_left, right: s.pad_right, top: s.pad_top, bottom: s.pad_bottom },
            kind: s.kind.into(),
            stacked: s.stacked,
            y_ticks: s.y_ticks as usize,
            max_x_labels: s.max_x_labels as usize,
            categories: s.categories,
            series: s.series,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct PtDto {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct RectDto {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl From<&Pt> for PtDto {
    fn from(p: &Pt) -> Self {
        PtDto { x: p.x, y: p.y }
    }
}

impl From<&Rect> for RectDto {
    fn from(r: &Rect) -> Self {
        RectDto { x: r.x, y: r.y, w: r.w, h: r.h }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct TickDto {
    pub value: f64,
    pub y: f64,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct XLabelDto {
    pub index: u32,
    pub x: f64,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ChartGeomDto {
    pub plot: RectDto,
    pub y_min: f64,
    pub y_max: f64,
    pub baseline: f64,
    pub y_ticks: Vec<TickDto>,
    pub x_labels: Vec<XLabelDto>,
    pub x_centers: Vec<f64>,
    pub lines: Vec<Vec<PtDto>>,
    pub areas: Vec<Vec<PtDto>>,
    pub bars: Vec<Vec<RectDto>>,
}

impl From<&ChartGeom> for ChartGeomDto {
    fn from(g: &ChartGeom) -> Self {
        let pts = |v: &Vec<Vec<Pt>>| v.iter().map(|l| l.iter().map(PtDto::from).collect()).collect();
        ChartGeomDto {
            plot: RectDto::from(&g.plot),
            y_min: g.y_min,
            y_max: g.y_max,
            baseline: g.baseline,
            y_ticks: g.y_ticks.iter().map(|t| TickDto { value: t.value, y: t.y, label: t.label.clone() }).collect(),
            x_labels: g.x_labels.iter().map(|l| XLabelDto { index: l.index as u32, x: l.x, text: l.text.clone() }).collect(),
            x_centers: g.x_centers.clone(),
            lines: pts(&g.lines),
            areas: pts(&g.areas),
            bars: g.bars.iter().map(|l| l.iter().map(RectDto::from).collect()).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct AltRowDto {
    pub label: String,
    pub values: Vec<String>,
}

#[uniffi::export]
pub fn kit_chart_layout(spec: ChartSpecDto) -> ChartGeomDto {
    ChartGeomDto::from(&chart::layout(&spec.into()))
}

#[uniffi::export]
pub fn kit_chart_hit_index(spec: ChartSpecDto, x: f64) -> Option<u32> {
    chart::hit_index(&chart::layout(&spec.into()), x).map(|i| i as u32)
}

#[uniffi::export]
pub fn kit_chart_alt_rows(spec: ChartSpecDto, series_names: Vec<String>) -> Vec<AltRowDto> {
    chart::alt_rows(&spec.into(), &series_names).into_iter().map(|r| AltRowDto { label: r.label, values: r.values }).collect()
}

#[uniffi::export]
pub fn kit_sparkline(values: Vec<f64>, width: f64, height: f64) -> Vec<PtDto> {
    chart::sparkline(&values, width, height).iter().map(PtDto::from).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum GaugeLevelDto {
    Ok,
    Warn,
    Crit,
}

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct GaugeGeomDto {
    pub track: RectDto,
    pub fill: RectDto,
    pub ratio: f64,
    pub level: GaugeLevelDto,
}

#[uniffi::export]
pub fn kit_gauge(value: f64, max: f64, width: f64, height: f64) -> GaugeGeomDto {
    let g = chart::gauge(value, max, width, height);
    let level = match g.level {
        GaugeLevel::Ok => GaugeLevelDto::Ok,
        GaugeLevel::Warn => GaugeLevelDto::Warn,
        GaugeLevel::Crit => GaugeLevelDto::Crit,
    };
    GaugeGeomDto { track: RectDto::from(&g.track), fill: RectDto::from(&g.fill), ratio: g.ratio, level }
}

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct HeatCellDto {
    pub rect: RectDto,
    pub level: u8,
    pub index: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct SizeDto {
    pub w: f64,
    pub h: f64,
}

#[uniffi::export]
pub fn kit_heatmap(values: Vec<f64>, columns: u32, cell: f64, gap: f64) -> Vec<HeatCellDto> {
    chart::heatmap(&values, columns as usize, cell, gap).iter().map(|c| HeatCellDto { rect: RectDto::from(&c.rect), level: c.level, index: c.index as u32 }).collect()
}

#[uniffi::export]
pub fn kit_heatmap_size(count: u32, columns: u32, cell: f64, gap: f64) -> SizeDto {
    let (w, h) = chart::heatmap_size(count as usize, columns as usize, cell, gap);
    SizeDto { w, h }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> ChartSpecDto {
        ChartSpecDto {
            width: 300.0,
            height: 140.0,
            pad_left: 30.0,
            pad_right: 10.0,
            pad_top: 10.0,
            pad_bottom: 20.0,
            kind: ChartKindDto::Line,
            stacked: false,
            y_ticks: 4,
            max_x_labels: 4,
            categories: vec!["a".into(), "b".into(), "c".into()],
            series: vec![vec![1.0, 3.0, 2.0]],
        }
    }

    #[test]
    fn qr_matches_core_vm() {
        let d = kit_qr_matrix("hello".into()).expect("qr");
        let m = qr::matrix("hello").expect("m");
        assert_eq!(d.width as usize, m.width);
        assert_eq!(d.rows_hex, m.rows_hex());
        assert_eq!(d.runs.len(), m.runs().len());
        assert_eq!(d.version as usize, m.version());
        assert_eq!(kit_qr_quiet_size(21, 4.0, 2), qr::quiet_size(21, 4.0, 2));
    }

    #[test]
    fn markdown_blocks_map_one_to_one() {
        let src = "# T\n\npara **b** [l](https://a.dev)\n\n- x\n- y\n\n```rs\nlet a;\n```\n\n| h |\n|---|\n| c |\n\n> q\n\n---\n";
        let core = markdown::layout(src);
        let out = kit_markdown_layout(src.into());
        assert_eq!(core.len(), out.len());
        assert!(matches!(out[0], MdBlockDto::Heading { level: 1, .. }));
        let MdBlockDto::Para { spans } = &out[1] else { panic!() };
        assert!(spans.iter().any(|s| s.bold) && spans.iter().any(|s| s.href.as_deref() == Some("https://a.dev")));
        assert!(out.iter().any(|b| matches!(b, MdBlockDto::Table { .. })));
        assert!(out.iter().any(|b| matches!(b, MdBlockDto::Rule)));
    }

    #[test]
    fn chart_layout_and_hit_follow_core() {
        let g = kit_chart_layout(spec());
        assert_eq!(g.x_centers.len(), 3);
        assert_eq!(g.lines.len(), 1);
        assert_eq!(g.lines[0].len(), 3);
        assert_eq!(kit_chart_hit_index(spec(), g.x_centers[1]), Some(1));
        assert_eq!(kit_chart_hit_index(spec(), -5.0), None);
        let alt = kit_chart_alt_rows(spec(), vec!["s".into()]);
        assert_eq!(alt.len(), 3);
        assert_eq!(alt[0].label, "a");
    }

    #[test]
    fn small_charts_map() {
        assert_eq!(kit_sparkline(vec![0.0, 10.0], 100.0, 20.0).len(), 2);
        assert_eq!(kit_gauge(95.0, 100.0, 48.0, 6.0).level, GaugeLevelDto::Crit);
        assert_eq!(kit_gauge(10.0, 100.0, 48.0, 6.0).level, GaugeLevelDto::Ok);
        let cells = kit_heatmap(vec![0.0, 1.0, 4.0], 2, 10.0, 2.0);
        assert_eq!(cells.len(), 3);
        assert_eq!(cells[0].level, 0);
        assert_eq!(cells[2].level, 4);
        let s = kit_heatmap_size(3, 2, 10.0, 2.0);
        assert_eq!((s.w, s.h), (22.0, 22.0));
    }
}
