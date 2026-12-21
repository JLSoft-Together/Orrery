# mac Git Log: refs tree + toolbar + phím J / K / F7 (MAC-B11C, một phần WP-08.P7.13)

Chưa làm (treo): Push dialog (preview + scan + account), StashMenu, account picker GHA-001, PR / CI (P7.14). Lý do: core-vm `git_refs::push` / `outgoing` / stash chưa có FFI, không sửa `ffi-swift` trong gói này.

## Refs tree (REF-001..006)
- `core-vm::git_refs::ref_tree` chưa có FFI: bản Swift `FeatureGit/Log/GitLogRefTree.swift` (`LogRefTree.build`, cùng luật: lọc không phân biệt hoa thường, section rỗng bị bỏ khi lọc, nhóm theo "/" , favorite lên đầu nhóm trực tiếp, id `head` / `local` / `remote/<r>` / `tags` / `r:<ref>`). Khi core mở FFI thì thay `build`, giữ `LogRefNode`.
- Dữ liệu từ snapshot `refs` (đã có hash / upstream / ahead / behind / gone: `GitLogRef` thêm field optional).
- `GitLogRefsModel` (`model.refsModel`): open, filter, collapsed, selected, favorites (max 200, theo repo, mặc định main / master), view group / tags; prefs `ccm.mac.log.v1.{refsOpen,refsView,favorites}` (UserDefaults, không dùng pref core).
- Click ref = lọc log theo ref, click lại bỏ lọc; Compare đặt `branch` + `notRef` (nhánh hiện tại), Swap / Clear có banner; Navigate = `engine.reveal` (max 10 trang), không thấy thì báo `log.branches.notLoaded`.
- View: `GitLogRefsView` (KitOutline), `GitLogRefsToolbar` (cột 32 pt: ẩn / hiện, Fetch, Update, Search, More), `GitLogRefsPanels` (banner compare + notice, dialog New branch + xác nhận Delete). Độ rộng refs 140..480 lưu `ccm.mac.log.v1.refs`.

## Ghi git (không đi qua core)
- `OrreryBridge/Git/GitBranchOps.swift`: `GitBranchOperating` + `ProcessGitSource`: `fetch --all --prune`, update (nhánh hiện tại `pull --ff-only`, nhánh khác `fetch <remote> <merge>:refs/heads/<n>` tức ff-only), `switch -c` / `branch`, `branch -d` (chỉ nhánh local không phải hiện tại, git tự từ chối nhánh chưa merge). Tên qua `GitRefName.isValid`, base không bắt đầu bằng "-".
- Xong mỗi thao tác: `log.reload()`.

## Phím (LOG-004, phím tắt web)
- `GitLogKeys.swift`: `LogKey.action` (thuần, có test) + `LogKeyMonitor` (NSEvent local monitor gắn theo cửa sổ, gỡ khi view rời). Chỉ xử lý khi first responder nằm trong khung pane Log và không phải NSText (ô nhập / editor) nên terminal và ô nhập không bị cướp.
- j / k: bảng commit đang focus thì chọn commit kế / trước; chỗ khác trong pane (diff mở) thì nhảy block. F7 / Shift+F7 block kế / trước, `]` `[` file kế / trước, Alt+↑↓ commit, Esc đóng diff full.

## Test
`FeatureGitTests/GitLogRefsTests`: `LogRefTreeTests`, `LogKeyTests`, `GitLogRefsModelTests` (repo git thật: pick, favorite, compare, create / delete, navigate), `GitBranchOpsTests` (bare remote thật: fetch, update, create, delete, tên sai).
