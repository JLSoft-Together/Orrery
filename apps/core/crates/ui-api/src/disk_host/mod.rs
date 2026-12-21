mod clean_types;
mod map_types;
mod misc_types;
mod move_types;
mod organize_types;

use crate::error::{ErrorCode, UiError};
use crate::git::fwd::NoArgs;
use crate::hostcall::call;
use crate::obj_req;
use crate::pos_req;
use crate::wire::StrArg;
use host_core::ipc::CallerPage;
use host_core::HostCore;
use serde_json::Value;

pub use clean_types::*;
pub use map_types::*;
pub use misc_types::*;
pub use move_types::*;
pub use organize_types::*;

pub const MAP_CHANNELS: &[&str] = &[
    "ccm:diskmap-volumes",
    "ccm:diskmap-status",
    "ccm:diskmap-scan",
    "ccm:diskmap-pause",
    "ccm:diskmap-resume",
    "ccm:diskmap-cancel",
    "ccm:diskmap-children",
    "ccm:diskmap-search",
    "ccm:diskmap-delete",
    "ccm:diskmap-reveal",
    "ccm:diskmap-history",
    "ccm:diskmap-fastscan",
    "ccm:diskmap-sizes",
    "ccm:diskmap-dupes",
    "ccm:diskmap-dupes-cancel",
    "ccm:diskmap-snap-list",
    "ccm:diskmap-snap-compare",
    "ccm:diskmap-schedule-get",
    "ccm:diskmap-schedule-set",
];

pub const MOVE_CHANNELS: &[&str] = &[
    "ccm:diskmove-list",
    "ccm:diskmove-pick",
    "ccm:diskmove-from-clean",
    "ccm:diskmove-volumes",
    "ccm:diskmove-plan",
    "ccm:diskmove-run",
    "ccm:diskmove-back",
    "ccm:diskmove-cancel",
    "ccm:diskmove-state",
    "ccm:diskmove-recover",
];

pub const CLEAN_CHANNELS: &[&str] = &["ccm:diskclean-categories", "ccm:diskclean-scan", "ccm:diskclean-cancel", "ccm:diskclean-delete", "ccm:diskclean-empty-bin", "ccm:diskclean-command"];

pub const ORGANIZE_CHANNELS: &[&str] = &[
    "ccm:organize-state",
    "ccm:organize-settings",
    "ccm:organize-add-source",
    "ccm:organize-remove-source",
    "ccm:organize-plan",
    "ccm:organize-run",
    "ccm:organize-undo",
    "ccm:organize-junk",
];

pub const APPS_CHANNELS: &[&str] = &["ccm:diskapps-list", "ccm:diskapps-uninstall", "ccm:diskapps-leftovers", "ccm:diskapps-delete", "ccm:diskapps-settings"];

pub const RAM_CHANNELS: &[&str] = &["ccm:diskram-snapshot", "ccm:diskram-kill", "ccm:sys-sample"];

pub fn channels() -> Vec<&'static str> {
    [MAP_CHANNELS, MOVE_CHANNELS, CLEAN_CHANNELS, ORGANIZE_CHANNELS, APPS_CHANNELS, RAM_CHANNELS].into_iter().flatten().copied().collect()
}

obj_req!(DiskMapScanReq { roots => "roots": v, level => "level": s, excludes => "excludes": v });
obj_req!(DiskMapChildrenReq { path => "path": v, sort => "sort": v, limit => "limit": v });
obj_req!(DiskMapSearchReq {
    query => "query": v,
    min_size => "minSize": v,
    max_size => "maxSize": v,
    after => "after": v,
    before => "before": v,
    kind => "kind": v,
    only => "only": v,
    under => "under": v,
    sort => "sort": v,
    limit => "limit": v,
});
obj_req!(DiskMapDeleteReq { paths => "paths": v, permanent => "permanent": v });
obj_req!(DiskMapHistoryReq { limit => "limit": v });
obj_req!(DiskMapFastScanReq { drive => "drive": v });
obj_req!(DiskMapSizesReq { paths => "paths": v });
obj_req!(DiskMapDupesReq { under => "under": v, min_size => "minSize": v, excludes => "excludes": v, level => "level": v });
obj_req!(DiskMapSnapCompareReq { id => "id": v, path => "path": v });
obj_req!(DiskMapScheduleSetReq { freq => "freq": v, telegram => "telegram": v });

obj_req!(DiskMoveFromCleanReq { path => "path": v, open => "open": v });
obj_req!(DiskMoveVolumesReq { candidate => "candidate": v });
obj_req!(DiskMovePlanReq { candidate => "candidate": v, volume => "volume": v });
obj_req!(DiskMoveRunReq { plan => "plan": v });
obj_req!(DiskMoveBackReq { moved => "move": v });
obj_req!(DiskMoveRecoverReq { pending => "pending": v, action => "action": v });

obj_req!(DiskCleanScanReq { ids => "ids": v, roots => "roots": v, open => "open": v });
obj_req!(DiskCleanDeleteReq { paths => "paths": v, permanent => "permanent": v, open => "open": v, one_tap => "oneTap": v });
obj_req!(DiskCleanCommandReq { path => "path": v });

obj_req!(OrganizeSettingsReq { source => "source": v, mode => "mode": v, kinds => "kinds": v, rules => "rules": v, auto => "auto": v });
obj_req!(OrganizePlanReq { source => "source": v });
obj_req!(OrganizeRunReq { plan => "plan": v, exclude => "exclude": v });
obj_req!(OrganizeUndoReq { run => "run": v });
pos_req!(OrganizeSourceReq { 0 source: v });

obj_req!(DiskAppsIdReq { id => "id": v });
obj_req!(DiskAppsDeleteReq { id => "id": v, paths => "paths": v, permanent => "permanent": v });

obj_req!(DiskRamKillReq { targets => "targets": v });

pub fn dispatch(core: &HostCore, page: CallerPage<'_>, channel: &str, args: &[Value]) -> Result<Value, UiError> {
    match channel {
        "ccm:diskmap-volumes" => call::<NoArgs, Vec<DiskVolume>>(core, page, channel, args),
        "ccm:diskmap-status" => call::<NoArgs, DiskMapStatus>(core, page, channel, args),
        "ccm:diskmap-scan" => call::<DiskMapScanReq, DiskStarted>(core, page, channel, args),
        "ccm:diskmap-pause" | "ccm:diskmap-resume" | "ccm:diskmap-cancel" | "ccm:diskmap-dupes-cancel" => call::<NoArgs, bool>(core, page, channel, args),
        "ccm:diskmap-children" => call::<DiskMapChildrenReq, Option<DiskChildren>>(core, page, channel, args),
        "ccm:diskmap-search" => call::<DiskMapSearchReq, DiskSearch>(core, page, channel, args),
        "ccm:diskmap-delete" => call::<DiskMapDeleteReq, DiskDeleteOutcome>(core, page, channel, args),
        "ccm:diskmap-reveal" => call::<StrArg, ()>(core, page, channel, args),
        "ccm:diskmap-history" => call::<DiskMapHistoryReq, Vec<DiskHistoryEntry>>(core, page, channel, args),
        "ccm:diskmap-fastscan" => call::<DiskMapFastScanReq, DiskStarted>(core, page, channel, args),
        "ccm:diskmap-sizes" => call::<DiskMapSizesReq, Option<DiskSizes>>(core, page, channel, args),
        "ccm:diskmap-dupes" => call::<DiskMapDupesReq, DiskStarted>(core, page, channel, args),
        "ccm:diskmap-snap-list" => call::<NoArgs, Vec<DiskSnapMeta>>(core, page, channel, args),
        "ccm:diskmap-snap-compare" => call::<DiskMapSnapCompareReq, Option<DiskSnapCompare>>(core, page, channel, args),
        "ccm:diskmap-schedule-get" => call::<NoArgs, DiskSchedule>(core, page, channel, args),
        "ccm:diskmap-schedule-set" => call::<DiskMapScheduleSetReq, DiskSchedule>(core, page, channel, args),
        "ccm:diskmove-list" => call::<NoArgs, Vec<DiskMoveCandidate>>(core, page, channel, args),
        "ccm:diskmove-pick" => call::<NoArgs, Option<DiskMoveCandidate>>(core, page, channel, args),
        "ccm:diskmove-from-clean" => call::<DiskMoveFromCleanReq, Option<DiskMoveCandidate>>(core, page, channel, args),
        "ccm:diskmove-volumes" => call::<DiskMoveVolumesReq, Vec<DiskMoveVolume>>(core, page, channel, args),
        "ccm:diskmove-plan" => call::<DiskMovePlanReq, DiskMovePlanOutcome>(core, page, channel, args),
        "ccm:diskmove-run" => call::<DiskMoveRunReq, DiskMoveOutcome>(core, page, channel, args),
        "ccm:diskmove-back" => call::<DiskMoveBackReq, DiskMoveOutcome>(core, page, channel, args),
        "ccm:diskmove-cancel" => call::<NoArgs, bool>(core, page, channel, args),
        "ccm:diskmove-state" => call::<NoArgs, DiskMoveState>(core, page, channel, args),
        "ccm:diskmove-recover" => call::<DiskMoveRecoverReq, DiskMoveOutcome>(core, page, channel, args),
        "ccm:diskclean-categories" => call::<NoArgs, Vec<DiskCleanCategory>>(core, page, channel, args),
        "ccm:diskclean-scan" => call::<DiskCleanScanReq, DiskCleanScan>(core, page, channel, args),
        "ccm:diskclean-cancel" => call::<NoArgs, bool>(core, page, channel, args),
        "ccm:diskclean-delete" => call::<DiskCleanDeleteReq, DiskDeleteOutcome>(core, page, channel, args),
        "ccm:diskclean-empty-bin" => call::<NoArgs, DiskCleanCommandOutcome>(core, page, channel, args),
        "ccm:diskclean-command" => call::<DiskCleanCommandReq, DiskCleanCommandOutcome>(core, page, channel, args),
        "ccm:organize-state" => call::<NoArgs, OrganizeState>(core, page, channel, args),
        "ccm:organize-settings" => call::<OrganizeSettingsReq, OrganizeState>(core, page, channel, args),
        "ccm:organize-add-source" => call::<OrganizeSourceReq, OrganizeAddSource>(core, page, channel, args),
        "ccm:organize-remove-source" => call::<OrganizeSourceReq, OrganizeState>(core, page, channel, args),
        "ccm:organize-plan" => call::<OrganizePlanReq, OrganizePlan>(core, page, channel, args),
        "ccm:organize-run" => call::<OrganizeRunReq, OrganizeRunOutcome>(core, page, channel, args),
        "ccm:organize-undo" => call::<OrganizeUndoReq, OrganizeUndoOutcome>(core, page, channel, args),
        "ccm:organize-junk" => call::<NoArgs, OrganizeJunk>(core, page, channel, args),
        "ccm:diskapps-list" => call::<NoArgs, DiskAppsList>(core, page, channel, args),
        "ccm:diskapps-uninstall" => call::<DiskAppsIdReq, DiskAppsOutcome>(core, page, channel, args),
        "ccm:diskapps-leftovers" => call::<DiskAppsIdReq, Option<DiskAppLeftovers>>(core, page, channel, args),
        "ccm:diskapps-delete" => call::<DiskAppsDeleteReq, DiskDeleteOutcome>(core, page, channel, args),
        "ccm:diskapps-settings" => call::<NoArgs, bool>(core, page, channel, args),
        "ccm:diskram-snapshot" => call::<NoArgs, DiskRamSnapshot>(core, page, channel, args),
        "ccm:diskram-kill" => call::<DiskRamKillReq, DiskRamKill>(core, page, channel, args),
        "ccm:sys-sample" => call::<NoArgs, SysSample>(core, page, channel, args),
        other => Err(UiError::with_detail(ErrorCode::NotFound, other)),
    }
}
