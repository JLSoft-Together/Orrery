# web-jinkit: G11 bộ project, G28 tra thư viện + từ cấm của jin

## Đường vào

| Việc | Bắt đầu ở |
|---|---|
| Đọc catalog / glossary của jin (Rust) | `apps/core/crates/core-desk/src/jin_kit.rs` (`ccm:jin-lib-index`, `ccm:jin-glossary`; bridge `jinLibIndex` / `jinGlossary` trong `apps/shell/shim/preload.ts`) |
| Bridge web + timeout 4s | `apps/web/src/core/lib/jinKit.ts` (`hasJinKit`, `jinLibIndex`, `jinGlossary`, `cleanModules`, `cleanRules`) |
| Palette `lib <từ khoá>` | `features/palette/lib/jinLib.ts` (`parseLibQuery`, `matchModules`, `showCommand`), `composables/usePaletteJinLib.ts`, nối ở `components/CommandPalette.vue` (`libItems`) |
| ChangesPane quét từ cấm | `features/git/lib/glossaryScan.ts` (`buildRules`, `scanDiff`, `groupHits`), `components/GlossaryBar.vue` (gắn trong `ChangesPane.vue`) |
| Bộ project | `features/workspace/lib/projectSets.ts` (thuần), `composables/useProjectSets.ts` (state + `useProjectSetTracker`), `components/ProjectSets.vue` (gắn trong `components/view/WorkspaceEmpty.vue`) |
| i18n | `apps/web/src/i18n/v122-jinkit.ts` (`jinKit.*`, `projectSets.*`) |

## Hành vi

- G28 (a): gõ `lib ads` trong Ctrl+K -> item nhóm Actions (id, nền tảng, mô tả). Chọn -> `workspace.runScript(cwd pane đang focus, 'node ~/.claude/jin/scripts/lib.mjs show <id>', { typeOnly: true })`: pane shell mới, gõ sẵn lệnh, KHÔNG Enter. `showCommand` chỉ nhận id `[A-Za-z0-9._/-]`.
- Nguồn catalog: `<JIN_LIBRARY | CLAUDE_CONFIG_DIR/jin-library | ~/.claude/jin-library>/index.json` (id, platform, summary, tags; max 2000 module, file max 4 MB). Chỉ đọc file local, không mạng, không chạy `lib.mjs`.
- G28 (b): `GlossaryBar` quét dòng THÊM của diff (`changesDiff`, max 40 file, bỏ binary / lock / quá lớn), debounce 600ms theo chữ ký danh sách file. Luật = dòng `strict=y` của `~/.claude/jin/claude/glossary/*.tsv` (cột `avoid` tách theo `,` `/` `·`, bỏ term không có chữ cái, bỏ phần trong backtick / ngoặc kép như `glossary.mjs check`). Hiện số chỗ, bấm mở danh sách (dòng, từ cấm, từ thay), bấm tên file chọn file đó. Không sửa file nào.
- Thiếu jin (file / thư mục không có, JSON hỏng, quá timeout): kênh trả `null` -> palette không hiện item, GlossaryBar không render. Không toast lỗi.
- Đường home không ra web / phone: Rust chỉ trả id / summary / tags và `avoid` / `use` / `strict`; lệnh dùng `~`.
- G11: tracker (mount trong `useWorkspaceView`) ghi mỗi ngày local các project root có pane terminal running vào `ccm.projectDays.v1` (30 ngày, chỉ localStorage). `suggestPairs`: cặp xuất hiện cùng ngày >= 3 ngày, chưa nằm trong bộ nào, chưa bấm Để sau (`ccm.projectSetsDismissed.v1`) -> banner "Lưu thành bộ?" trên Home (màn trống Workspace).
- Bộ lưu ở `ccm.projectSets.v1` (max 8 bộ, 2-6 project, mỗi project có thể gắn 1 layout đã lưu). "Mở tất cả": mỗi project theo `planItem` = layout đã chọn, hoặc layout `openOnStart`, hoặc tab mới preset mặc định; qua `start.openLayout` / `workspace.launch`. KHÔNG gửi prompt, không `git pull`.
- Thẻ bộ hiện nhánh + trạng thái git từng project (sạch / N thay đổi / sau N commit) từ `changesStatus(root)`; không đọc được thì ghi "không đọc được git".

## Bất biến

- Nhóm palette dùng `actions` để không đụng `NextGroup` / thứ tự nhóm. Đừng thêm Enter vào lệnh điền sẵn.
- Key localStorage có `.v1`; đổi dạng dữ liệu thì bump.
- Test: `features/palette/lib/jinLib.test.ts`, `features/git/lib/glossaryScan.test.ts`, `features/workspace/lib/projectSets.test.ts`, Rust `jin_kit::tests`.
