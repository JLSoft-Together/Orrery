use super::types::*;
use super::types_data::*;
use crate::git::fwd::bind;
use crate::pos_req;
use crate::wire::StrArg;
use core_desk::Desk;

pub const MODULE: &str = "devices";
pub const CHANNELS: &[&str] = &[
    "ccm:dev-rec-start",
    "ccm:dev-rec-stop",
    "ccm:dev-rec-cancel",
    "ccm:dev-rec-save",
    "ccm:dev-rec-discard",
    "ccm:devfs-list",
    "ccm:devfs-mkdir",
    "ccm:devfs-delete",
    "ccm:devfs-pull",
    "ccm:devfs-push",
    "ccm:devfs-cancel",
    "ccm:devfs-open",
    "ccm:perf-history",
    "ccm:perf-clear",
    "ccm:perf-reset",
    "ccm:perf-measure",
    "ccm:perf-cold",
    "ccm:appdata-list",
    "ccm:appdata-db-open",
    "ccm:appdata-db-rows",
    "ccm:appdata-db-query",
    "ccm:appdata-db-close",
    "ccm:appdata-prefs-read",
    "ccm:appdata-prefs-write",
    "ccm:appdata-prefs-restore",
    "ccm:appdata-export",
    "ccm:appdata-import",
];

pos_req!(RecSaveReq { 0 token: s, 1 name: s });
pos_req!(DevFsListReq { 0 id: s, 1 scope: v, 2 dir: s });
pos_req!(DevFsMkdirReq { 0 id: s, 1 scope: v, 2 dir: s, 3 name: s });
pos_req!(DevFsDeleteReq { 0 id: s, 1 scope: v, 2 path: s, 3 dir: b });
pos_req!(DevFsTransferReq { 0 id: s, 1 request: v });
pos_req!(DevFsOpenReq { 0 local: s, 1 mode: s });
pos_req!(PerfResetReq { 0 id: s, 1 pkg: s });
pos_req!(PerfMeasureReq { 0 id: s, 1 pkg: s, 2 device: v });
pos_req!(AppDataListReq { 0 id: s, 1 pkg: s });
pos_req!(AppDbOpenReq { 0 id: s, 1 pkg: s, 2 name: s });
pos_req!(AppDbRowsReq { 0 handle: s, 1 table: s, 2 page: u });
pos_req!(AppDbQueryReq { 0 handle: s, 1 sql: v });
pos_req!(AppPrefsReq { 0 id: s, 1 pkg: s, 2 name: s });
pos_req!(AppDataImportReq { 0 id: s, 1 pkg: s, 2 device: s });
pos_req!(AppPrefsWriteReq { 0 id: s, 1 pkg: s, 2 name: s, 3 edit: v });

pub fn register(desk: &mut Desk) {
    bind::<StrArg, RecStart>(desk, MODULE, "ccm:dev-rec-start");
    bind::<StrArg, RecStop>(desk, MODULE, "ccm:dev-rec-stop");
    bind::<StrArg, DevResult>(desk, MODULE, "ccm:dev-rec-cancel");
    bind::<RecSaveReq, RecSave>(desk, MODULE, "ccm:dev-rec-save");
    bind::<StrArg, bool>(desk, MODULE, "ccm:dev-rec-discard");
    bind::<DevFsListReq, DevFsList>(desk, MODULE, "ccm:devfs-list");
    bind::<DevFsMkdirReq, DevFsResult>(desk, MODULE, "ccm:devfs-mkdir");
    bind::<DevFsDeleteReq, DevFsResult>(desk, MODULE, "ccm:devfs-delete");
    bind::<DevFsTransferReq, DevFsPulled>(desk, MODULE, "ccm:devfs-pull");
    bind::<DevFsTransferReq, DevFsPushed>(desk, MODULE, "ccm:devfs-push");
    bind::<StrArg, bool>(desk, MODULE, "ccm:devfs-cancel");
    bind::<DevFsOpenReq, bool>(desk, MODULE, "ccm:devfs-open");
    bind::<StrArg, PerfHistory>(desk, MODULE, "ccm:perf-history");
    bind::<StrArg, PerfHistory>(desk, MODULE, "ccm:perf-clear");
    bind::<PerfResetReq, PerfReset>(desk, MODULE, "ccm:perf-reset");
    bind::<PerfMeasureReq, PerfMeasure>(desk, MODULE, "ccm:perf-measure");
    bind::<PerfMeasureReq, PerfMeasure>(desk, MODULE, "ccm:perf-cold");
    bind::<AppDataListReq, AppDataList>(desk, MODULE, "ccm:appdata-list");
    bind::<AppDbOpenReq, AppDbOpen>(desk, MODULE, "ccm:appdata-db-open");
    bind::<AppDbRowsReq, AppDbRows>(desk, MODULE, "ccm:appdata-db-rows");
    bind::<AppDbQueryReq, AppDbRows>(desk, MODULE, "ccm:appdata-db-query");
    bind::<StrArg, bool>(desk, MODULE, "ccm:appdata-db-close");
    bind::<AppPrefsReq, AppPrefs>(desk, MODULE, "ccm:appdata-prefs-read");
    bind::<AppPrefsWriteReq, AppPrefs>(desk, MODULE, "ccm:appdata-prefs-write");
    bind::<AppPrefsReq, AppPrefs>(desk, MODULE, "ccm:appdata-prefs-restore");
    bind::<AppDataListReq, AppDataExport>(desk, MODULE, "ccm:appdata-export");
    bind::<AppDataImportReq, AppDataImport>(desk, MODULE, "ccm:appdata-import");
}
