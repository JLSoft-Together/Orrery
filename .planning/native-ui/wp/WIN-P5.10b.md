# WIN-P5.10b launch: templates, recent, account, MRU, agent choice

## Nhật ký
- 2026-12-17 audit xong: win có NewSessionView (agent/model/worktree), switcher không MRU, choose_agent gộp 1 dòng (cắt cả dấu cách cuối). core-vm đã có workspace::templates + shortcuts::mru.
- Thêm vm/launch_prefs.rs (MruEntry, touch/forget/order_keys/recent_paths, sanitize) + Prefs.{launch_templates, project_defaults, project_mru}; LaunchRequest.{options, prefill, account}.
- Thêm features/launch/extras.rs (+ extras/tests.rs): template chọn/CRUD, project default, recent, account, soon (limit), draft form; template_form.rs, extras_parts.rs; view.rs nối.
- 2026-12-17 xong: test 809 pass (5 suite), clippy lib sạch, report ghi.
