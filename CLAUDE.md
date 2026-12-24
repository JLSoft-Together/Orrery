# CLAUDE.md

Guidance for Claude Code in this repo. Scope source of truth: `PLAN.md`. Verified data sources: `docs/claude-code-integration.md` (Claude Code 2.1.289), `docs/codex-integration.md` (Codex CLI 0.162.0). History (v1 to v108): `docs/features-history.md`. Tauri + Vue web UI (4.x) removed 2026-12-18 (git history only).

## What this is

**Orrery**: local-only desktop app (Windows exe: Rust GPUI `apps/win`; macOS dmg: SwiftUI `apps/mac`; shared Rust core `apps/core`) that observes Claude Code and Codex CLI sessions in realtime (sessions, terminals, agent hierarchy), plus Workspace panes, Disk, Devices, Run pane, Telegram bot and phone app (Orrery Remote). Old prefixes kept: npm `@ccm/*`, `CCM_*`, `ccm.*` keys, appId `dev.ccm.monitor`, data dir `ccm`.

## Commands

npm workspaces (no pnpm). From repo root:

- `npm install`; `npm test` (Vitest in `apps/pwa`, `packages/*`); `npm run typecheck` (`tsc` / `vue-tsc`; no linter).
- `npm run qa`: fast check from `git diff` (`scripts/qa-fast.mjs`, native map `scripts/qa-native-map.json`). Flags `--dry`, `--no-cargo`, `--no-native`, `--base=<ref>`.
- Rust: `cargo test --locked -j 4` in `apps/core` (`--workspace`) and `apps/win` (PowerShell: Git Bash `link` shadows `link.exe`); Windows app: `cargo run -j 4` in `apps/win`. New win test files: list in `apps/win/tests/suite/main.rs`. Mac: `apps/mac` (`xcodegen generate`, `xcodebuild`).
- Release: `npm run dist:native -- --win|--mac --preview|--stable` (`scripts/dist-native.mjs`); version source: `source` in `apps/core/version.json`; phone APK staged in `resources/apk/` (`scripts/phone-apk.mjs`).
- Golden cases (`core-vm/tests/golden`) are frozen specs; after a hand edit: `node scripts/golden-check.mjs --accept <module> --reason "..."`.
- E2E: `npm run e2e -w @ccm/e2e-native`. Phone check: `node scripts/qa-remote.mjs`. Fake sessions: `node scripts/demo-fixture.mjs`.
- Env vars: `docs/env.md`. `orrery-core serve` needs `CCM_APP_KEY` (native host sets it) or `--dev`.

## Architecture

```
apps/win            Windows app, Rust GPUI: kit, features, i18n, packaging (Packager.toml, nsis)
apps/mac            macOS app, SwiftUI (OrreryUI, Feature*), Rust core via ffi-swift
apps/core/crates    Rust: host-core (hosts, MCP `orrery`, phone remote, toasts, tray), core-vm (view models),
                    ui-base (i18n, theme tokens), ui-api, term-core, core-serve, core-http, core-store,
                    core-monitor, core-transcript, core-pty, core-desk (`ccm:*` channels), core-disk, core-toast,
                    core-remote-proto, ffi-swift, layer-rules
packages/shared     event protocol + shared types; packages/mist-tokens (theme JSON), packages/habblaud
apps/pwa, apps/mobile, apps/android, apps/relay   phone clients, Cloudflare relay; apps/layout-daemon: layoutlib daemon
```

Contracts: on connect one `snapshot`, then incremental events (`packages/shared/src/types.ts`); unknown events / fields ignored, unknown statuses map to `unknown`. Identity comes from process / session, never the title. Prefer official hooks and session files over scraping ANSI; do not guess undocumented formats. On disconnect keep the last state, marked stale. No high-frequency polling, no database.

## Core principle and owner-approved exceptions

**Observe, Normalize, Broadcast, Render.** Monitoring never sends prompts to Claude Code, never calls the Claude API, never spawns another LLM agent (zero extra tokens). Owner-approved exceptions, full text in `docs/core-principle.md` (record a new one there first):

1. v51 Compact: one handoff prompt into an idle pane the owner picked, then `/compact` + resume line (§11x).
2. v81 withdrawn 2026-12-22 (DeepSeek removed).
3. v82 `/bot-tele-receive`: a paired Telegram message mentioning the bot is submitted into that project's pane (§11an).
4. Tap on a `telegram_send` button an agent attached types its value into that pane (§11an).
5. MCP `open_session` with `submit: true` submits its prompt in the new pane; links never submit (§11w).
6. v100 click menu: an owner click (button bar, chip, toast, push, Inbox row) on a Claude / Codex choice menu types the chosen key; never answered by itself (§11as).
7. v97 Orrery Remote: paired, end-to-end encrypted phone may open / close panes, type, edit files, run git / commands; prompts submit immediately; off by default; v120 role per phone (view / chat / full); secrets never leave the machine (§11au).
8. v98 push: notifications carry agent, session, project, pending question, masked, max 120 characters; per-phone "Include content" (`remote-integration.md` §7.6).
9. v117 Review with Codex: ChangesPane button opens a Codex pane running `codex review` on uncommitted changes, only on the owner's click.
10. Native UI toast reply (2026-12-09): text the owner types in the OS notification of a waiting pane, or (2026-12-17) of an agent idle at an empty prompt, goes into that pane plus Enter; refused once that turn moved on.
11. v120 F18 read-only share link `/app/g#<code>` for chosen panes (30 min to 24 h, one-time ticket); guest sees only pane list, status, masked chat.
12. v120 G14: Run pane builds a release APK / AAB only on the owner's click, after a green preflight.
13. v120 G16: an owner-picked APK / AAB goes to a paired phone over LAN or relay with a one-time, expiring token.
14. v120 G21: a paired `full` phone controls desktop adb test devices (5 actions, snapshot); wipe / reinstall confirm.
15. v120 G25: tapping an owner-written Telegram reply template types it into the pane only while that turn waits, never on a permission prompt.
16. Native O11 (2026-12-15): desktop pairs another desktop over the phone protocol (Noise, LAN / relay), role view / chat / full per machine; secrets never leave the machine (SPEC-11).
17. Mac Devices "Send to agent" (2026-12-21): owner click pastes a screenshot path into the picked agent pane, no Enter.
18. "Open in Orrery" (2026-12-23): owner click + one confirm stops an idle external Claude / Codex agent process and resumes that session in a new pane; never during a turn or pending question, never automatic.
19. Desktop Chat view (2026-12-24): text the owner types in its message box and sends goes into that pane plus Enter; refused while a menu is open or the terminal box holds text.

## Hard rules

- Never show token counts without reliable data; never invent values.
- Sanitize session contents, env, secrets and raw tool arguments before the frontend or logs. Exception: `tool.span` carries absolute `path` + `access` of Edit / Write / MultiEdit / NotebookEdit / Read only (§11ar).
- No horizontal scroll in any view.
- All UI strings via the i18n catalogs (`en`, `vi`: `apps/core/crates/ui-base/i18n`, `apps/win/i18n`, mac `HostL10n`); all colors via theme tokens (dark / light); status = icon + text + color, never color alone. Rules: `.planning/COLOR-SYSTEM.md`.
- Theme and shape tokens come from `ui-base` (`apps/core/crates/ui-base/src/theme`, generated by `scripts/gen-theme-native.mjs`): never branch on the theme id in a component.
- Design system Apple (macOS HIG), spec `.planning/AUDIT-v18-deck-reference.md` §4. Themes: `orrery-light` / `orrery-dark`, `galaxy` (dark default); older themes behind "View all". Details: `docs/visual-style.md`.
- Fonts: bundled (`assets/fonts`, `scripts/gen-fonts-native.mjs`), never from the network.
- Visual style: dense, calm dev tool; no gradients, no blur (panels solid). Exception: faint static Galaxy stars (`ccm.stars*`).
- Frontend work: load skills `frontend-design:frontend-design` and `ui-ux-pro-max:ui-ux-pro-max`; new UI / features start with an HTML wireframe.
- No comments in code (owner rule). "Why" / invariant notes go to `.code_index/`, `.planning/` or `bug_pool/`.

## Code index

Read `.code_index/lookup.md` first, then 1-2 module files (listed in `.code_index/README.md`). After a task update the module file and one line in `_meta.md`; run `node scripts/index-check.mjs`.

Deviations from `PLAN.md` only when a Claude Code limitation forces them, documented in `docs/claude-code-integration.md`.
