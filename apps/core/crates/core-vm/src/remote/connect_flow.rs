use std::collections::{BTreeMap, BTreeSet, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{field, ser_num_map};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConnectName {
    Idle,
    Consent,
    Enabling,
    EnableFail,
    Install,
    UsbInstalling,
    UsbFail,
    QrInstall,
    QrInstalled,
    QrExpired,
    InstallIos,
    IosNoRelay,
    PairWait,
    PairExpired,
    PairConfirm,
    Denied,
    Paired,
    Testing,
    TestDone,
    TestWarn,
    PushHelp,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConnectUsbError {
    Restricted,
    Storage,
    Signature,
    Downgrade,
    Abi,
    Offline,
    Unauthorized,
    Timeout,
    NoDevice,
    Pair,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConnectPlatform {
    Android,
    Ios,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConnectPairHint {
    None,
    SameWifi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConnectEnableFail {
    Port,
    Timeout,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectState {
    pub name: ConnectName,
    pub platform: ConnectPlatform,
    pub usb_error: Option<ConnectUsbError>,
    pub enable_fail: Option<ConnectEnableFail>,
    pub pair_hint: ConnectPairHint,
    pub retries: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ConnectEvent {
    Start {
        #[serde(rename = "remoteOn")]
        remote_on: bool,
    },
    ConsentYes,
    ConsentNo,
    EnableDone,
    EnableFailed {
        reason: ConnectEnableFail,
    },
    RetryEnable,
    Platform {
        platform: ConnectPlatform,
        relay: bool,
    },
    ChooseUsb,
    ChooseQr,
    AlreadyInstalled,
    UsbDone,
    UsbFailed {
        error: ConnectUsbError,
    },
    QrFetched,
    QrExpired,
    QrRenew,
    PairConfirming,
    PairExpired {
        relay: bool,
    },
    PairRenew,
    PairDenied,
    Paired,
    Tick,
    Checked {
        warn: bool,
    },
    PushYes,
    PushNo,
    Recheck,
    Skip,
    Back,
    Cancel,
    RemoteOff,
}

pub const ENABLE_TIMEOUT_MS: u64 = 10_000;
pub const PAIRED_HOLD_MS: u64 = 1_500;
pub const PAIR_CONFIRM_MS: u64 = 45_000;

pub fn initial_connect() -> ConnectState {
    ConnectState { name: ConnectName::Idle, platform: ConnectPlatform::Android, usb_error: None, enable_fail: None, pair_hint: ConnectPairHint::None, retries: 0 }
}

pub fn connect_step(name: ConnectName) -> u8 {
    use ConnectName as N;
    match name {
        N::Idle | N::Consent | N::Enabling | N::EnableFail | N::Done => 0,
        N::Install | N::UsbInstalling | N::UsbFail | N::QrInstall | N::QrInstalled | N::QrExpired | N::InstallIos | N::IosNoRelay => 1,
        N::PairWait | N::PairExpired | N::PairConfirm | N::Denied | N::Paired => 2,
        N::Testing | N::TestDone | N::TestWarn | N::PushHelp => 3,
    }
}

pub fn is_wizard_open(name: ConnectName) -> bool {
    name != ConnectName::Idle && name != ConnectName::Done
}

pub fn is_linked(name: ConnectName) -> bool {
    use ConnectName as N;
    matches!(name, N::Paired | N::Testing | N::TestDone | N::TestWarn | N::PushHelp | N::Done)
}

pub fn is_qr_install(name: ConnectName) -> bool {
    matches!(name, ConnectName::QrInstall | ConnectName::QrInstalled | ConnectName::QrExpired)
}

fn is_fresh(name: ConnectName) -> bool {
    use ConnectName as N;
    matches!(name, N::Idle | N::Consent | N::Enabling | N::EnableFail | N::Done)
}

fn to(s: &ConnectState, name: ConnectName) -> ConnectState {
    ConnectState { name, usb_error: None, enable_fail: None, pair_hint: ConnectPairHint::None, ..s.clone() }
}

fn install_of(s: &ConnectState) -> ConnectState {
    to(s, if s.platform == ConnectPlatform::Ios { ConnectName::InstallIos } else { ConnectName::Install })
}

pub fn reduce_connect(s: &ConnectState, e: &ConnectEvent) -> ConnectState {
    use ConnectEvent as E;
    use ConnectName as N;
    if matches!(e, E::RemoteOff) {
        return if is_fresh(s.name) { s.clone() } else { initial_connect() };
    }
    let stay = || s.clone();
    match s.name {
        N::Idle => match e {
            E::Start { remote_on } => {
                if *remote_on {
                    install_of(&initial_connect())
                } else {
                    to(s, N::Consent)
                }
            }
            E::Recheck => to(s, N::Testing),
            _ => stay(),
        },
        N::Done => match e {
            E::Start { .. } => install_of(&initial_connect()),
            E::Recheck => to(s, N::Testing),
            _ => stay(),
        },
        N::Consent => match e {
            E::ConsentYes => to(s, N::Enabling),
            E::ConsentNo | E::Cancel => to(s, N::Idle),
            _ => stay(),
        },
        N::Enabling => match e {
            E::EnableDone => install_of(s),
            E::EnableFailed { reason } => ConnectState { enable_fail: Some(*reason), ..to(s, N::EnableFail) },
            E::Cancel => to(s, N::Idle),
            _ => stay(),
        },
        N::EnableFail => match e {
            E::RetryEnable => to(s, N::Enabling),
            E::Cancel | E::Back => to(s, N::Idle),
            _ => stay(),
        },
        N::Install | N::InstallIos | N::IosNoRelay => reduce_install(s, e),
        N::UsbInstalling => match e {
            E::UsbDone => to(s, N::PairConfirm),
            E::UsbFailed { error } => ConnectState { usb_error: Some(*error), ..to(s, N::UsbFail) },
            E::Cancel | E::Back => to(s, N::Install),
            _ => stay(),
        },
        N::UsbFail => match e {
            E::ChooseUsb => ConnectState { retries: s.retries + 1, ..to(s, N::UsbInstalling) },
            E::ChooseQr => to(s, N::QrInstall),
            E::Back | E::Cancel => to(s, N::Install),
            _ => stay(),
        },
        N::QrInstall | N::QrInstalled | N::QrExpired => reduce_qr(s, e),
        N::PairWait | N::PairExpired => reduce_pair(s, e),
        N::PairConfirm => match e {
            E::Paired => to(s, N::Paired),
            E::PairDenied => to(s, N::Denied),
            E::PairExpired { relay } => expired(s, *relay),
            E::Cancel | E::Back => install_of(s),
            _ => stay(),
        },
        N::Denied => match e {
            E::PairRenew => to(s, N::PairWait),
            E::Back | E::Cancel => install_of(s),
            _ => stay(),
        },
        N::Paired => match e {
            E::Tick => to(s, N::Testing),
            _ => stay(),
        },
        N::Testing => match e {
            E::Checked { warn } => to(s, if *warn { N::TestWarn } else { N::TestDone }),
            _ => stay(),
        },
        N::TestDone | N::TestWarn | N::PushHelp => reduce_test(s, e),
    }
}

fn expired(s: &ConnectState, relay: bool) -> ConnectState {
    ConnectState { pair_hint: if relay { ConnectPairHint::None } else { ConnectPairHint::SameWifi }, ..to(s, ConnectName::PairExpired) }
}

fn reduce_install(s: &ConnectState, e: &ConnectEvent) -> ConnectState {
    use ConnectEvent as E;
    use ConnectName as N;
    if let E::Platform { platform, relay } = e {
        return match platform {
            ConnectPlatform::Android => ConnectState { platform: ConnectPlatform::Android, ..to(s, N::Install) },
            ConnectPlatform::Ios => ConnectState { platform: ConnectPlatform::Ios, ..to(s, if *relay { N::InstallIos } else { N::IosNoRelay }) },
        };
    }
    if s.name == N::IosNoRelay {
        return if matches!(e, E::Back | E::Cancel) { to(s, N::Idle) } else { s.clone() };
    }
    match e {
        E::ChooseUsb if s.name == N::Install => to(s, N::UsbInstalling),
        E::ChooseQr if s.name == N::Install => to(s, N::QrInstall),
        E::AlreadyInstalled => to(s, N::PairWait),
        E::Back | E::Cancel => to(s, N::Idle),
        _ => s.clone(),
    }
}

fn reduce_qr(s: &ConnectState, e: &ConnectEvent) -> ConnectState {
    use ConnectEvent as E;
    use ConnectName as N;
    let installed = s.name == N::QrInstalled;
    match e {
        E::QrFetched if s.name == N::QrInstall => to(s, N::QrInstalled),
        E::QrExpired if s.name != N::QrExpired => to(s, N::QrExpired),
        E::QrRenew => to(s, N::QrInstall),
        E::PairConfirming if installed => to(s, N::PairConfirm),
        E::Paired if installed => to(s, N::Paired),
        E::PairDenied if installed => to(s, N::Denied),
        E::AlreadyInstalled => to(s, N::PairWait),
        E::Back | E::Cancel => to(s, N::Install),
        _ => s.clone(),
    }
}

fn reduce_pair(s: &ConnectState, e: &ConnectEvent) -> ConnectState {
    use ConnectEvent as E;
    use ConnectName as N;
    if s.name == N::PairWait {
        match e {
            E::PairConfirming => return to(s, N::PairConfirm),
            E::PairDenied => return to(s, N::Denied),
            E::PairExpired { relay } => return expired(s, *relay),
            _ => {}
        }
    }
    match e {
        E::PairRenew => to(s, N::PairWait),
        E::Paired => to(s, N::Paired),
        E::Back | E::Cancel => install_of(s),
        _ => s.clone(),
    }
}

fn reduce_test(s: &ConnectState, e: &ConnectEvent) -> ConnectState {
    use ConnectEvent as E;
    use ConnectName as N;
    match e {
        E::PushYes | E::Skip => to(s, N::Done),
        E::PushNo if s.name != N::PushHelp => to(s, N::PushHelp),
        E::Recheck => to(s, N::Testing),
        E::Back | E::Cancel => to(s, N::Done),
        _ => s.clone(),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairBaseline {
    pub ids: Vec<String>,
    #[serde(serialize_with = "ser_num_map")]
    pub paired_at: BTreeMap<String, f64>,
}

fn device_id(d: &Value) -> Option<&str> {
    field(d, "deviceId").and_then(Value::as_str)
}

fn paired_at(d: &Value) -> f64 {
    field(d, "pairedAt").and_then(Value::as_f64).unwrap_or(f64::NAN)
}

pub fn pair_baseline(devices: &[Value]) -> PairBaseline {
    let ids: BTreeSet<String> = devices.iter().filter_map(|d| device_id(d).map(String::from)).collect();
    let mut at = BTreeMap::new();
    for d in devices {
        if let Some(id) = device_id(d) {
            at.insert(id.to_string(), paired_at(d));
        }
    }
    PairBaseline { ids: ids.into_iter().collect(), paired_at: at }
}

pub fn find_new_device<'a>(devices: &'a [Value], base: &PairBaseline) -> Option<&'a Value> {
    let known: HashSet<&str> = base.ids.iter().map(String::as_str).collect();
    devices.iter().find(|d| {
        let revoked = field(d, "state").and_then(Value::as_str) == Some("revoked");
        let id = device_id(d).unwrap_or("");
        let before = base.paired_at.get(id).copied().unwrap_or(0.0);
        !revoked && (!known.contains(id) || paired_at(d) > before)
    })
}
