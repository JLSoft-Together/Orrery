use core_vm::motion::{self, Ease, Mode, MotionPrefs, SpinnerFrame, Token};
use core_vm::sky;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum MotionModeDto {
    Full,
    Reduced,
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum MotionTokenDto {
    Instant,
    Press,
    Fast,
    Base,
    Slow,
    Signal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum MotionEaseDto {
    Standard,
    Enter,
    Exit,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MotionParamsDto {
    pub mode: MotionModeDto,
    pub animates: bool,
    pub moves: bool,
    pub shift_px: f32,
    pub scale: f32,
    pub list_enter_ms: u32,
    pub list_exit_ms: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct SpinnerFrameDto {
    pub rotating: bool,
    pub angle_deg: f32,
    pub sweep_deg: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct CheckPopDto {
    pub scale: f32,
    pub eased: f32,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SkyLayerDto {
    pub name: String,
    pub tile_w: u32,
    pub tile_h: u32,
    pub opacity: f32,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SkyTileDto {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SkyGridDto {
    pub cols: u32,
    pub rows: u32,
}

impl From<Mode> for MotionModeDto {
    fn from(m: Mode) -> Self {
        match m {
            Mode::Full => MotionModeDto::Full,
            Mode::Reduced => MotionModeDto::Reduced,
            Mode::Off => MotionModeDto::Off,
        }
    }
}

impl From<MotionModeDto> for Mode {
    fn from(m: MotionModeDto) -> Self {
        match m {
            MotionModeDto::Full => Mode::Full,
            MotionModeDto::Reduced => Mode::Reduced,
            MotionModeDto::Off => Mode::Off,
        }
    }
}

impl From<MotionTokenDto> for Token {
    fn from(t: MotionTokenDto) -> Self {
        match t {
            MotionTokenDto::Instant => Token::Instant,
            MotionTokenDto::Press => Token::Press,
            MotionTokenDto::Fast => Token::Fast,
            MotionTokenDto::Base => Token::Base,
            MotionTokenDto::Slow => Token::Slow,
            MotionTokenDto::Signal => Token::Signal,
        }
    }
}

impl From<MotionEaseDto> for Ease {
    fn from(e: MotionEaseDto) -> Self {
        match e {
            MotionEaseDto::Standard => Ease::Standard,
            MotionEaseDto::Enter => Ease::Enter,
            MotionEaseDto::Exit => Ease::Exit,
        }
    }
}

fn prefs(mode: MotionModeDto) -> MotionPrefs {
    MotionPrefs::new(Some(mode.into()), false)
}

#[uniffi::export]
pub fn motion_effective(stored: Option<String>, os_reduced: bool) -> MotionModeDto {
    motion::effective(stored.as_deref(), os_reduced).into()
}

#[uniffi::export]
pub fn motion_token_ms(mode: MotionModeDto, token: MotionTokenDto) -> u32 {
    motion::token_ms(mode.into(), token.into())
}

#[uniffi::export]
pub fn motion_params(mode: MotionModeDto) -> MotionParamsDto {
    let p = prefs(mode);
    MotionParamsDto {
        mode,
        animates: p.animates(),
        moves: p.moves(),
        shift_px: p.shift(),
        scale: p.scale(),
        list_enter_ms: p.list_enter_ms(),
        list_exit_ms: p.list_exit_ms(),
    }
}

#[uniffi::export]
pub fn motion_stagger_ms(mode: MotionModeDto, index: u32) -> u32 {
    prefs(mode).stagger_ms(index)
}

#[uniffi::export]
pub fn motion_ease_points(ease: MotionEaseDto) -> Vec<f32> {
    Ease::from(ease).points().to_vec()
}

#[uniffi::export]
pub fn motion_ease_value(ease: MotionEaseDto, t: f32) -> f32 {
    Ease::from(ease).curve()(t)
}

#[uniffi::export]
pub fn motion_spinner_frame(mode: MotionModeDto, elapsed_ms: u64) -> SpinnerFrameDto {
    match motion::spinner_frame(&prefs(mode), elapsed_ms) {
        SpinnerFrame::Rotating { angle_deg, sweep_deg } => SpinnerFrameDto { rotating: true, angle_deg, sweep_deg },
        SpinnerFrame::Static => SpinnerFrameDto { rotating: false, angle_deg: 0.0, sweep_deg: 0.0 },
    }
}

#[uniffi::export]
pub fn motion_bell_angle_deg(mode: MotionModeDto, elapsed_ms: u32) -> f32 {
    motion::bell_angle_deg(&prefs(mode), elapsed_ms)
}

#[uniffi::export]
pub fn motion_check_pop(mode: MotionModeDto, elapsed_ms: u32) -> CheckPopDto {
    let (scale, eased) = motion::check_pop(&prefs(mode), elapsed_ms);
    CheckPopDto { scale, eased }
}

fn layer_named(name: &str) -> Option<&'static sky::Layer> {
    sky::GALAXY_LAYERS.iter().find(|l| l.name == name)
}

#[uniffi::export]
pub fn sky_layers(stars_on: bool, dark: bool) -> Vec<SkyLayerDto> {
    sky::layers(stars_on, dark)
        .iter()
        .map(|l| SkyLayerDto { name: l.name.to_owned(), tile_w: l.tile_w, tile_h: l.tile_h, opacity: l.opacity })
        .collect()
}

#[uniffi::export]
pub fn sky_tile_grid(width_px: u32, height_px: u32, layer: String, scale: u32) -> Option<SkyGridDto> {
    let l = layer_named(&layer)?;
    let (cols, rows) = sky::tile_grid(width_px, height_px, l, scale);
    Some(SkyGridDto { cols, rows })
}

#[uniffi::export]
pub fn sky_rasterize(layer: String, scale: u32) -> Option<SkyTileDto> {
    let t = sky::rasterize(layer_named(&layer)?, scale.clamp(1, 4));
    Some(SkyTileDto { width: t.width, height: t.height, rgba: t.rgba })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effective_and_tokens_follow_core_vm() {
        assert_eq!(motion_effective(None, true), MotionModeDto::Reduced);
        assert_eq!(motion_effective(Some("off".into()), true), MotionModeDto::Off);
        assert_eq!(motion_token_ms(MotionModeDto::Full, MotionTokenDto::Base), 220);
        assert_eq!(motion_token_ms(MotionModeDto::Reduced, MotionTokenDto::Base), 120);
        assert_eq!(motion_token_ms(MotionModeDto::Off, MotionTokenDto::Fast), 0);
    }

    #[test]
    fn params_and_spinner() {
        let p = motion_params(MotionModeDto::Full);
        assert!(p.animates && p.moves);
        assert_eq!(p.list_enter_ms, 220);
        assert!(!motion_params(MotionModeDto::Reduced).moves);
        let s = motion_spinner_frame(MotionModeDto::Full, 600);
        assert!(s.rotating);
        assert!((s.angle_deg - 180.0).abs() < 0.01);
        assert!(!motion_spinner_frame(MotionModeDto::Reduced, 600).rotating);
    }

    #[test]
    fn ease_endpoints() {
        assert_eq!(motion_ease_points(MotionEaseDto::Standard), vec![0.2, 0.0, 0.0, 1.0]);
        assert_eq!(motion_ease_value(MotionEaseDto::Enter, 0.0), 0.0);
        assert_eq!(motion_ease_value(MotionEaseDto::Enter, 1.0), 1.0);
        let mid = motion_ease_value(MotionEaseDto::Enter, 0.5);
        assert!(mid > 0.5 && mid < 1.0);
    }

    #[test]
    fn sky_layers_and_rasterize() {
        assert!(sky_layers(false, true).is_empty());
        assert!(sky_layers(true, false).is_empty());
        let layers = sky_layers(true, true);
        assert_eq!(layers.len(), 3);
        let tile = sky_rasterize(layers[1].name.clone(), 2).unwrap();
        assert_eq!((tile.width, tile.height), (layers[1].tile_w * 2, layers[1].tile_h * 2));
        assert_eq!(tile.rgba.len(), (tile.width * tile.height * 4) as usize);
        assert!(tile.rgba.chunks(4).any(|p| p[3] > 0));
        assert!(sky_rasterize("nope".into(), 1).is_none());
        let g = sky_tile_grid(240, 220, layers[1].name.clone(), 1).unwrap();
        assert_eq!((g.cols, g.rows), (2, 2));
    }
}
