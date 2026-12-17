# CLAUDE.md

Guidance for Claude Code in this repo. Scope source of truth: `PLAN.md`. Verified data sources: `docs/claude-code-integration.md` (Claude Code 2.1.289), `docs/codex-integration.md` (Codex CLI 0.162.0). History (v1 to v108): `docs/features-history.md`.

## What this is

**Orrery**: local-only desktop app (Windows exe, macOS dmg; Tauri 2 + Rust core + Vue UI) that observes Claude Code and Codex CLI sessions in realtime (sessions, terminals, agent hierarchy), plus Workspace panes, Disk, Devices, Run pane, Telegram bot and phone app (Orrery Remote). Old prefixes kept: npm `@ccm/*`, `CCM_*`, `ccm.*` keys, appId `dev.ccm.monitor`, data dir `ccm`.

## Commands

npm workspaces (no pnpm). From repo root:

- `npm install`; `npm test` (Vitest; one file: `npm test -w @ccm/web -- <path>`); `npm run typecheck` (`tsc` / `vue-tsc`; no linter).
- `npm run qa`: fast check from `git diff` (`scripts/qa-fast.mjs`: typecheck, `vitest related`, touched crates, mapped E2E). Flags `--dry`, `--no-e2e`, `--no-cargo`, `--base=<ref>`.
- `npm run dev`: `orrery-core serve --dev` (`127.0.0.1:4317`, no app key, no terminals) + Vite (`127.0.0.1:5173`). Give it its own `CCM_DATA_DIR`.
- `npm run shell:dev`: build web, generate the shim (`scripts/gen-desk-shim.mjs`), run the Tauri shell (debug: port 4419, temp data dir).
- `npm run dist` (host OS only: `dist:win` NSIS, `dist:mac` dmg, via `scripts/dist-tauri.mjs`).
- E2E (CDP): `npm run e2e -w @ccm/shell` or `node apps/shell/e2e/<name>.cjs`, after building web, shim, shell.
- Rust: `cargo test --locked -j 4` in `apps/core` and in `apps/shell` (PowerShell on Windows; Git Bash `link` shadows `link.exe`).
- Phone check: `node scripts/qa-remote.mjs`. Fake sessions: `node scripts/demo-fixture.mjs` (flags in `docs/env.md`).
- Env vars: `docs/env.md`. The app serves only when the shell starts it (`CCM_APP_KEY`) or with `--dev`.

## Architecture

```
apps/shell          Tauri 2 shell (Rust): window, tray, shim `window.ccmDesktop`, hosts, MCP `orrery`, phone remote host, disk
apps/core/crates    Rust: core-serve (orrery-core serve), core-http, core-store, core-monitor, core-transcript,
                    core-sources, core-procs, core-pty, core-desk (all `ccm:*` channels), core-disk, core-toast,
                    core-bridge, core-remote-proto / -wasm
apps/web            Vue 3 + TS + Vite + Tailwind + Pinia + vue-i18n: core (shared), app, features/<f> under src/
packages/shared     event protocol + shared types; packages/mist-tokens, packages/habblaud (Office, lazy)
apps/pwa, apps/mobile, apps/relay   phone clients and Cloudflare relay; apps/layout-daemon: Kotlin layoutlib daemon
```

Contracts: on connect one `snapshot`, then incremental events (`packages/shared/src/types.ts`); unknown events / fields ignored, unknown statuses map to `unknown`. Identity comes from process / session, never the title. Prefer official hooks and session files over scraping ANSI; do not guess undocumented formats. On disconnect keep the last state, marked stale. No high-frequency polling, no database.

## Core principle and owner-approved exceptions

**Observe, Normalize, Broadcast, Render.** Monitoring never sends prompts to Claude Code, never calls the Claude API, never spawns another LLM agent (zero extra tokens). Owner-approved exceptions, full text in `docs/core-principle.md` (record a new one there first):

1. v51 Compact: one handoff prompt into an idle pane the owner picked, then `/compact` + resume line (§11x).
2. v81 DeepSeek `hand_back` submits one fixed prompt into the pane that opened it (§11am).
3. v82 `/bot-tele-receive`: a paired Telegram message mentioning the bot is submitted into that project's pane (§11an).
4. Tap on a `telegram_send` button an agent attached types its value into that pane (§11an).
5. MCP `open_session` with `submit: true` submits its prompt in the new pane; links never submit (§11w).
6. v100 click menu: an owner click (button bar, chip, toast, push, Inbox row) on a Claude / Codex choice menu types the chosen key; never answered by itself (§11as).
7. v97 Orrery Remote: paired, end-to-end encrypted phone may open / close panes, type, edit files, run git / commands; prompts submit immediately; off by default; v120 role per phone (view / chat / full); secrets never leave the machine (§11au).
8. v98 push: notifications carry agent, session, project, pending question, masked, max 120 characters; per-phone "Include content" (`remote-integration.md` §7.6).
9. v117 Review with Codex: ChangesPane button opens a Codex pane running `codex review` on uncommitted changes, only on the owner's click.
10. Native UI toast reply (2026-12-09): text the owner types in the OS notification of a waiting pane, or (2026-12-17) of an agent that just finished and sits idle at an empty prompt, and sends is written into that pane plus Enter; refused once that turn moved on.
11. v120 F18 read-only share link `/app/g#<code>` for chosen panes (30 min to 24 h, one-time ticket); guest sees only pane list, status, masked chat.
12. v120 G14: Run pane builds a release APK / AAB only on the owner's click, after a green preflight.
13. v120 G16: an owner-picked APK / AAB goes to a paired phone over LAN or relay with a one-time, expiring token.
14. v120 G21: a paired `full` phone controls desktop adb test devices (5 actions, snapshot); wipe / reinstall confirm.
15. v120 G25: tapping an owner-written Telegram reply template types it into the pane only while that turn waits, never on a permission prompt.
16. Native O11 (2026-12-15): desktop pairs another desktop over the phone protocol (Noise, LAN / relay), role view / chat / full per machine; secrets never leave the machine (SPEC-11).

## Hard rules

- Never show token counts without reliable data; never invent values.
- Sanitize session contents, env, secrets and raw tool arguments before the frontend or logs. Exception: `tool.span` carries absolute `path` + `access` of Edit / Write / MultiEdit / NotebookEdit / Read only (§11ar).
- No horizontal page scroll (`overflow-x-hidden`).
- All UI strings via vue-i18n (`en`, `vi`); all colors via theme tokens (dark / light); status = icon + text + color, never color alone. Rules: `.planning/COLOR-SYSTEM.md`.
- Shape tokens (`--radius-*`, `--ccm-*` in `style.css` / `themes.css`) and utilities (`ccm-panel`, `ccm-chip`, `ccm-seg`...): never branch on the theme id in a component.
- Design system Apple (macOS HIG), spec `.planning/AUDIT-v18-deck-reference.md` §4. Themes: `orrery-light` / `orrery-dark`, `galaxy` (dark default); older themes behind "View all". Details: `docs/visual-style.md`.
- Fonts: bundled (`fonts.css`), never from the network.
- Visual style: dense, calm dev tool; no gradients, no `backdrop-filter`, no blur (Mist panels solid, `data-glass='reduced'`; blur froze resizing). Exceptions: faint static Galaxy stars (`ccm.stars*`), mist background under `:root[data-ui='next']`.
- Frontend work: load skills `frontend-design:frontend-design` and `ui-ux-pro-max:ui-ux-pro-max`; new UI / features start with an HTML wireframe.
- No comments in code (owner rule). "Why" / invariant notes go to `.code_index/`, `.planning/` or `bug_pool/`.

## Code index

Read `.code_index/lookup.md` first, then 1-2 module files (listed in `.code_index/README.md`). After a task update the module file and one line in `_meta.md`; run `node scripts/index-check.mjs`. Web import rules: `apps/web/src/importRules.test.ts`; move files with `scripts/web-move.mjs`.

Deviations from `PLAN.md` only when a Claude Code limitation forces them, documented in `docs/claude-code-integration.md`.
