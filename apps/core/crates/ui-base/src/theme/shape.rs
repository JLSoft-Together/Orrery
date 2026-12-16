use super::generated::{self, Kind, Shape, FRAME_SHAPE};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub struct RadiusDef {
    pub window: u16,
    pub card: u16,
    pub control: u16,
    pub inner: u16,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub struct SpaceDef {
    pub gap_shell: u16,
    pub pane_ring_w: u16,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub struct DensityDef {
    pub row: u16,
    pub tab: u16,
    pub pane_head: u16,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct EdgeDef {
    pub card_shadow: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct LabelDef {
    pub font: String,
    pub case: String,
    pub tracking_milli_em: i16,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ShapeDef {
    pub radius: RadiusDef,
    pub space: SpaceDef,
    pub density: DensityDef,
    pub edge: EdgeDef,
    pub label: LabelDef,
}

impl ShapeDef {
    pub fn matches(&self, s: &Shape) -> bool {
        s.radius_window == self.radius.window
            && s.radius_card == self.radius.card
            && s.radius_control == self.radius.control
            && s.radius_inner == self.radius.inner
            && s.gap_shell == self.space.gap_shell
            && s.pane_ring_w == self.space.pane_ring_w
            && s.row == self.density.row
            && s.tab == self.density.tab
            && s.pane_head == self.density.pane_head
            && s.label_mono == (self.label.font == "mono")
            && s.label_upper == (self.label.case == "uppercase")
            && s.label_tracking_milli_em == self.label.tracking_milli_em
            && s.card_shadow == Some(self.edge.card_shadow.as_str())
    }
}

impl Shape {
    pub fn label_tracking_em(&self) -> f32 {
        f32::from(self.label_tracking_milli_em) / 1000.0
    }

    pub fn is_frame(&self) -> bool {
        *self == FRAME_SHAPE
    }
}

pub fn shape(id: &str) -> &'static Shape {
    generated::shape(id)
}

pub fn has_own_shape(id: &str) -> bool {
    generated::theme(id).is_some_and(|t| t.kind == Kind::Legacy)
}
