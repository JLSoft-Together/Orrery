# ui-api: domain git + worktree typed (WP-02.17b)

Khung chung, bất biến: `ui-api.md`.


| File | Nội dung |
|---|---|
| `apps/core/crates/ui-api/src/git/fwd.rs` | `bind::<Req, Resp>(desk, module, channel)` bắt handler cũ qua `core_desk::Caller::handler` TRƯỚC khi đăng ký typed đè lên cùng kênh (không nhân đôi state `Latest` / `Busy` / `CheckpointStore` / `GitHub` / emitter / host link); macro `dto!` (derive serde + ts-rs), `json_req!`, `text_req!`; `NoArgs`; dùng `wire::ToArgs` |
| `apps/core/crates/ui-api/src/git/reply.rs` | `GitFail` (ok:false + error + detail / kept / permission / ran / path), `GitOk`, `SecretBlock`, macro `reply!` (enum untagged `Failed(GitFail)` / `Done(T)`) |
| `apps/core/crates/ui-api/src/git/{changes,commit,log,branch,github}.rs` | 36 kênh `ccm:changes-*`, `ccm:git-*`, `ccm:log-*`, `ccm:gh-*` (module `previewGit` và `github`) |
| `apps/core/crates/ui-api/src/worktree/{wt,overlap,checkpoint}.rs` | 20 kênh `ccm:wt-*`, `ccm:overlap-*`, `ccm:wt-sweep`, `ccm:checklist`, `ccm:cp-*` |
| `apps/core/crates/ui-api/tests/contract_{git,wt,gh}.rs`, `tests/repo/` | repo git thật trong temp (có remote bare + worktree, ngày commit cố định): chạy cùng 1 kịch bản với Desk cũ và Desk có `ui_api::git::register` / `worktree::register`, so JSON từng bước (`same`); fixture `tests/contract/ccm_<kênh>[.fail].json` ghi bằng `UI_API_RECORD=1 cargo test -p ui-api --test contract_git`; `contract_gh` roundtrip tay các shape cần mạng |

- Gọi `ui_api::git::register(desk, env)` và `ui_api::worktree::register(desk, env)` SAU `Desk::standard` (cần handler cũ có sẵn; thiếu thì kênh trả `notFound`).
- Resp ép từ `Value` của handler cũ: field handler cũ có mà struct thiếu sẽ bị mất im lặng, nên mọi shape mới phải có fixture / ca kịch bản. `error` là `String` (không enum) vì handler cũ trả nhiều mã; mã đã biết ghi ở `apps/web/src/core/lib/preview.ts` và `packages/shared/src/github.ts`.
- Union theo `op` (`gh-pr`, `gh-ci`): Req là enum tag `op` với biến `Invalid` (op lạ hoặc args sai thành `Invalid`, handler cũ trả `invalid`); Resp là enum untagged, mỗi biến `deny_unknown_fields` để không nuốt shape của biến khác.
- Khác biệt nhỏ chấp nhận: `watch` của `gh-pr merge` null thành vắng mặt; field Option của `SecretBlock` null thành vắng mặt.

