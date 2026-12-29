# Open HTML in Browser Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A floating bar of installed-browser icons over an open HTML file in Files; one click opens the page in that browser through Orrery's local server.

**Architecture:** The UI asks the existing channel `ccm:preview-url` for a `http://127.0.0.1:<port>/<token>/...` URL, then starts the chosen browser itself. Listing and launching sit behind a small host interface on each platform (registry on Windows, `NSWorkspace` on mac), so UI tests use a fake. Core only gains a secret-file block in the preview server.

**Tech Stack:** Rust, GPUI, `windows` 0.62, `windows-registry` 0.6, SwiftUI, AppKit, XCTest.

**Spec:** `docs/superpowers/specs/2026-12-30-html-open-in-browser-design.md`

## Global Constraints

- No new channel, no new server, no webview, no new dependency (a new feature flag of the `windows` crate is allowed).
- Bar shows only for `.html` / `.htm`, in viewer and editor, top right of the code area, always visible, clear of minimap and scrollbar.
- Real app icon per browser; tooltip and accessibility label are the app name; globe icon when the icon cannot be read.
- Default browser first, the rest by name; Internet Explorer is dropped; no in-IDE preview button; no browser means no bar.
- Dirty file: save first, open only after the save succeeds. Failed or conflicting save: do not open.
- Browser is started directly with the URL as a single argument, never through a shell.
- No comments in code. Files in `apps/win` stay at or under 400 lines. `src/features` uses kit and tokens only (`apps/win/tests/arch.rs`). Solid panel, no blur or gradient. Strings in `en` and `vi`.
- Tests never start a real browser.
- The main working tree holds unrelated uncommitted work. Commit only this plan and its spec to `master` first (owner OK needed), then work in a worktree from that commit; stage files by name, never `git add -A`.
- Run cargo from PowerShell with `--locked -j 4`.

## Review Focus

1. A file with a secret-like name, such as `credentials.html`: a clear "cannot open" note, not a browser tab showing 404 (Tasks 1, 3).
2. Switching to another file while the save or URL request is pending: the old page does not open (Tasks 3, 5).
3. Clicking while another save waiter is pending (app closing): that waiter still gets its answer (Task 3).
4. A browser uninstalled after the list was read: an error note, no crash (Tasks 2, 3).
5. A path with spaces or Vietnamese letters: the URL is percent-encoded and opens (Task 1).

---

### Task 1: Preview server refuses secret files

**Files:**
- Modify: `apps/core/crates/host-core/src/preview/serve.rs` (`PreviewServer::target_for`, `PreviewServer::handle`)
- Test: `apps/core/crates/host-core/src/preview/serve_tests.rs`

**Interfaces:**
- Consumes: `core_store::secret::is_secret_path(path: &str) -> bool`
- Produces: `target_for` returns `None` for a secret file, so `ccm:preview-url` answers `null`; `handle` answers 404 for one.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn secret_files_are_never_served() {
    let dir = scratch("secret");
    for f in [".env", "server.pem", "credentials.html", "index.html", "app.css", "app.js"] {
        fs::write(join(&dir, f), b"x").unwrap();
    }
    let s = PreviewServer::new(9);
    let tok = s.register(&dir).unwrap();
    for f in [".env", "%2Eenv", "server.pem", "credentials.html"] {
        assert_eq!(get(&s, "GET", &format!("/{tok}/{f}"), &[]).status, 404, "{f}");
    }
    for f in ["index.html", "app.css", "app.js"] {
        assert_eq!(get(&s, "GET", &format!("/{tok}/{f}"), &[]).status, 200, "{f}");
    }
    let roots = [dir.clone()];
    assert!(s.target_for(&join(&dir, "credentials.html"), &roots).is_none());
    assert!(s.target_for(&join(&dir, "index.html"), &roots).is_some());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn names_with_spaces_and_accents_open() {
    let dir = scratch("accents");
    fs::write(join(&dir, "trang chủ.html"), b"x").unwrap();
    let s = PreviewServer::new(9);
    let t = s.target_for(&join(&dir, "trang chủ.html"), &[dir.clone()]).unwrap();
    assert!(t.url.is_ascii() && t.url.contains("trang%20ch"));
    assert_eq!(get(&s, "GET", &path_of(&t.url), &[]).status, 200);
    let _ = fs::remove_dir_all(&dir);
}
```

Add `#[cfg(unix)] a_link_to_a_secret_file_is_not_served`: symlink `open.txt` to `.env` in the same root, expect 404.

- [ ] **Step 2: Run them.** In `apps/core`: `cargo test --locked -j 4 -p host-core serve`. Expected: `secret_files_are_never_served` fails (200 instead of 404); the accents test already passes.
- [ ] **Step 3: Implement.** In `handle`, check both the requested path and the resolved `real` path (after the `index.html` step). In `target_for`, check `real`.
- [ ] **Step 4: Run the same command.** Expected: all pass.
- [ ] **Step 5: Commit** both files: `fix(core): preview server never serves secret files`

### Task 2: Windows finds and starts browsers

**Files:**
- Create: `apps/win/src/vm/browsers.rs` (types, trait, global)
- Create: `apps/win/src/os/browsers.rs` (pure parsing and ordering, plus `host()`)
- Create: `apps/win/src/os/win/browsers.rs` (registry, icon, launch)
- Modify: `apps/win/src/vm/mod.rs`, `apps/win/src/os/mod.rs`, `apps/win/src/os/win/mod.rs`, `apps/win/src/window/core_boot.rs:83`
- Test: unit tests in `apps/win/src/os/browsers.rs`

**Interfaces:**
- Produces, in `crate::vm::browsers`:

```rust
#[derive(Clone)]
pub struct Browser { pub id: String, pub name: String, pub icon: Option<Arc<RenderImage>> }
pub trait BrowserHost: Send + Sync {
    fn list(&self) -> Vec<Browser>;
    fn open(&self, id: &str, url: &str) -> bool;
}
#[derive(Clone)]
pub struct BrowserHub(pub Arc<dyn BrowserHost>);
impl Global for BrowserHub {}
```

- Produces, in `crate::os::browsers`:

```rust
#[derive(Clone, Debug, PartialEq)]
pub struct RawBrowser { pub key: String, pub name: String, pub exe: PathBuf, pub icon: Option<String>, pub prog_id: Option<String> }
pub fn exe_of(command: &str) -> Option<PathBuf>;
pub fn icon_of(spec: &str) -> Option<(PathBuf, i32)>;
pub fn arrange(found: Vec<RawBrowser>, default_prog_id: Option<&str>) -> Vec<RawBrowser>;
pub fn openable(url: &str) -> bool;
pub fn host() -> Arc<dyn BrowserHost>;
```

- [ ] **Step 1: Write the failing unit tests**
  - `exe_of_reads_quoted_and_bare_commands`: `"C:\Program Files\A\a.exe" --x` gives `C:\Program Files\A\a.exe`; `C:\Program Files\Internet Explorer\iexplore.exe` gives itself; empty string gives `None`.
  - `icon_of_reads_the_index`: `C:\a.exe,0` gives index `0`; `C:\a.exe,-9` gives `-9`; `C:\a.exe` gives `0`.
  - `arrange_puts_the_default_first_and_drops_ie`: input Edge (`MSEdgeHTM`), Brave (`BraveHTML`), IE, Chrome (`ChromeHTML`) with default `ChromeHTML` gives Google Chrome, Brave, Microsoft Edge.
  - `arrange_drops_the_same_exe_twice`: two entries whose exe differs only in letter case give one.
  - `arrange_without_a_known_default_sorts_by_name`.
  - `openable_only_takes_the_local_server`: true for `http://127.0.0.1:5000/t/a.html`; false for `file:///c:/a.html`, `--flag`, `https://example.com`, `http://127.0.0.1.example.com/`.
- [ ] **Step 2: Run.** In `apps/win`: `cargo test --locked -j 4 --lib browsers`. Expected: does not compile, functions missing.
- [ ] **Step 3: Implement the pure functions**, then rerun. Expected: pass.
- [ ] **Step 4: Implement the Windows host** in `os/win/browsers.rs`.
  - Read `SOFTWARE\Clients\StartMenuInternet\<key>` in HKLM and HKCU: default value is the name, `shell\open\command` the exe, `DefaultIcon` the icon, `Capabilities\URLAssociations` value `https` the prog id. Skip entries whose exe does not exist.
  - Default: `ProgId` in `HKCU\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https\UserChoice`.
  - Icon: `PrivateExtractIconsW` at 32 px, wrapped in `icon::OwnedIcon`, read with `GetIconInfo` + `GetDIBits` as top-down 32-bit BGRA (the byte order `RenderImage` wants, see `to_bgra` in `vm/image_load.rs`). Delete both bitmaps from `GetIconInfo`.
  - `list` caches in a `OnceLock` inside the host. `open` returns false unless `openable(url)`, the id is in the list, and `Command::new(exe).arg(url).spawn()` succeeds.
  - `os::browsers::host()` returns this on Windows; elsewhere a host with an empty list whose `open` returns false.
- [ ] **Step 5: Install it** next to `ChannelHub` in `core_boot.rs`: `cx.set_global(BrowserHub(crate::os::browsers::host()))`. Do not add it to `install_globals`, which tests use.
- [ ] **Step 6: Add a Windows-only test** `this_machine_lists_edge_with_an_icon`, marked `#[ignore]`: a name contains `Edge`, its icon is `Some`, no exe is `iexplore.exe`, and `open("missing", "http://127.0.0.1:1/")` is false. Run `cargo test --locked -j 4 --lib browsers -- --include-ignored`. Expected: pass on this machine.
- [ ] **Step 7: Commit** the files above: `feat(win): list installed browsers and start one with a URL`

### Task 3: Browser bar in the Windows Files view

**Files:**
- Create: `.planning/wireframes/html-browser-bar.html`
- Create: `apps/win/src/features/files/browser_bar.rs`
- Modify: `apps/win/src/features/files/mod.rs`, `view.rs` (one field), `load.rs` (`start_load`), `closing.rs` (`save_then` becomes `pub(super)`), `states.rs` (`code_panel`), `edit_render.rs` (`edit_panel`), `apps/win/src/ui/kit/controls.rs`, `apps/win/i18n/w5/{en,vi}.json`
- Test: create `apps/win/tests/files_browser.rs`, register it in `apps/win/tests/suite/main.rs`

**Interfaces:**
- Consumes: `BrowserHub`, `Browser`, `BrowserHost` from Task 2; `FilesView::save_then(&mut self, done: Waiter, cx)` where `Waiter = Box<dyn FnOnce(bool, &mut App)>`; `request` from `vm::channels`.
- Produces:

```rust
pub fn is_html(path: &str) -> bool;
#[derive(Default)]
pub(super) struct BrowserBar { pub list: Vec<Browser>, pub loaded: bool, pub note: Option<&'static str>, pub token: u64 }
impl FilesView {
    pub fn browser_names(&self) -> Vec<String>;
    pub fn browser_note(&self) -> Option<&'static str>;
    pub fn open_in_browser(&mut self, id: &str, cx: &mut Context<Self>);
    pub(super) fn load_browsers(&mut self, cx: &mut Context<Self>);
    pub(super) fn browser_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement>;
}
```

- Kit: `pub fn image_button(id: impl Into<ElementId>, image: Option<Arc<RenderImage>>, fallback: Icon, label: SharedString, cx: &App) -> Stateful<Div>`, same frame as `icon_button_sized(.., ButtonSize::Sm, ..)`, `label` set on the e2e/accessibility node.
- Debug selectors: `files-browser-bar`, `files-browser-<index>`, `files-browser-note`.

- [ ] **Step 1: Draw the wireframe** as one static HTML page, dark and light: viewer, editor, narrow pane, missing icon, error note. Load the skills `frontend-design` (or the closest installed one) and `ui-ux-pro-max:ui-ux-pro-max` first. **Show it to the owner and wait for their OK before Step 2.**
- [ ] **Step 2: Write the failing tests** with `files_w5_kit` and a fake host that records `open(id, url)` calls and can be told to fail. The kit's `Disk` answers unknown channels with an error, so add `preview_url: Mutex<Option<Value>>` to it, returned (or `null`) for `ccm:preview-url`.
  - `the_bar_shows_only_for_html`: bounds of `files-browser-bar` exist for `/r/index.html` and `/r/OLD.HTM`, not for `/r/a.rs`; still there after `start_edit`.
  - `no_browser_means_no_bar`: empty host list, and also no `BrowserHub` global.
  - `the_bar_stays_clear_of_the_minimap`: bar right edge is at or left of the minimap's left edge.
  - `a_clean_file_opens_at_once`: one open with the clicked id and the served URL, zero writes.
  - `a_dirty_file_is_saved_first`: one write, then one open; disk text holds the typed text.
  - `a_failed_or_conflicting_save_does_not_open`: once with `deny_write`, once with the file changed on disk; zero opens and `edit_note()` is `Some`.
  - `switching_files_cancels_the_open`: `open_in_browser`, then `open_file("/r/b.txt")` before `run_until_parked`; zero opens.
  - `a_refused_url_and_a_failed_start_say_so`: `null` URL gives note `files.browser.denied`; host failure gives `files.browser.failed`; both draw `files-browser-note`; opening another file clears it.
  - Unit test in `closing.rs`, `a_second_waiter_does_not_drop_the_first`: with a save in flight, two `save_then` calls both get an answer.
- [ ] **Step 3: Run.** In `apps/win`: `cargo test --locked -j 4 --test suite files_browser`. Expected: does not compile, `open_in_browser` missing.
- [ ] **Step 4: Implement.**
  - `save_then`: when `waiting` is already set, chain it so both run with the same result.
  - `open_in_browser`: bump `token`, clear the note, call `save_then`. The waiter may run while the view is being updated, so it must re-enter through `cx.defer` and a weak entity. Continue only on `true`, with the same token and the same open path. Then `request` `ccm:preview-url` with `[path]`, recheck token and path, read `url`, and call `BrowserHost::open` on `background_spawn`.
  - `load_browsers`: called by `start_load` for an HTML path when `loaded` is false; runs `list()` on `background_spawn`. `start_load` also bumps `token` and clears the note.
  - Bar: `absolute`, top right inside the `relative` box around the code (not the minimap), solid `kit::popover` surface in a row, `occlude()` so a click does not move the caret. Right offset leaves room for the scrollbar. The note sits under the bar with `Icon::Error` and text.
  - Strings: `files.browser.denied` = "This file cannot be opened in a browser" / "Không mở được file này bằng trình duyệt"; `files.browser.failed` = "Could not start the browser" / "Không chạy được trình duyệt".
- [ ] **Step 5: Run in parallel-safe order** (one cargo process at a time, they share the target lock): the Step 3 command, then `cargo test --locked -j 4 --test suite files_`, then `cargo test --locked -j 4 --test suite arch`, then `cargo test --locked -j 4 --lib closing`. Expected: all pass.
- [ ] **Step 6: Commit** the files above: `feat(win): open an HTML file in an installed browser from Files`

### Task 4: Check the real Windows app

**Files:** none in the repo; the sample page goes in the session scratchpad.

- [ ] **Step 1: Make a sample folder** with `index.html`, `css/app.css` loaded as `/css/app.css`, `app.js` as a module that imports `lib.js`, `data.json` read with `fetch`, and `.env` read with `fetch`. The page prints each result.
- [ ] **Step 2: Run** `cargo run -j 4` in `apps/win`, open the folder as a project, and open `index.html` in Files.
- [ ] **Step 3: Click Chrome, Brave and Edge.** Expected in each: CSS applied, module and JSON shown, `.env` reported as 404. Icons are sharp and in the right colours, in dark and light themes.
- [ ] **Step 4: Edit the file without saving and click a browser.** Expected: file saved, new text in the page.
- [ ] **Step 5: Close Orrery.** Expected: the browser stays open.
- [ ] **Step 6: Report** what was seen, with screenshots. Fix failures under the task that owns them.

### Task 5: Browser bar on mac

Needs a Mac. If none is available, stop here and report this task as not done; do not commit unbuilt Swift.

**Files:**
- Create: `apps/mac/Sources/FeatureFiles/Model/BrowserHost.swift`, `apps/mac/Sources/FeatureFiles/Model/FilesModel+Browser.swift`, `apps/mac/Sources/FeatureFiles/Views/BrowserBar.swift`
- Modify: `apps/mac/Sources/FeatureFiles/Model/FilesModel.swift`, `Views/FilesView.swift` (`content`, case `.text`), `Views/FileEditViews.swift` (`FileEditPanel`), `apps/mac/Sources/OrreryUI/Resources/Localizable.xcstrings`
- Test: `apps/mac/Tests/FeatureFilesTests/BrowserBarTests.swift`

**Interfaces:**
- Consumes: `FileEdit.saveThen(_ done: @escaping (Bool) -> Void)`, `finder.channels`, channel `ccm:preview-url`.
- Produces:

```swift
struct BrowserApp: Identifiable { let id: String; let name: String; let icon: NSImage? }
@MainActor protocol BrowserHost {
    func list() -> [BrowserApp]
    func open(_ id: String, _ url: URL) async -> Bool
}
enum BrowserRules {
    static func isHTML(_ path: String) -> Bool
    static func arrange(_ apps: [BrowserApp], defaultId: String?) -> [BrowserApp]
}
extension FilesModel { func openInBrowser(_ id: String) async }
```

`FilesModel` gains `var browserHost: any BrowserHost = WorkspaceBrowsers()`, `browsers: [BrowserApp]`, `browserNote: String?`. `id` is the bundle identifier.

- [ ] **Step 1: Write the failing tests** on `EditCase` with a fake host and `disk.force("ccm:preview-url", ...)`: `testArrangePutsTheDefaultFirstAndDropsDuplicates`, `testOnlyHTMLShowsBrowsers`, `testCleanFileOpensAtOnce`, `testDirtyFileIsSavedFirst`, `testFailedSaveDoesNotOpen`, `testSwitchingFilesCancelsTheOpen` (hold `ccm:preview-url`, open `b.txt`, release), `testRefusedURLAndFailedStartSetANote`. Same expectations and note keys as Task 3.
- [ ] **Step 2: Run** in `apps/mac`: `swift test --filter BrowserBarTests`. Expected: does not compile.
- [ ] **Step 3: Implement.** `WorkspaceBrowsers` keeps apps found by `NSWorkspace.urlsForApplications(toOpen:)` for both an `https` URL and `UTType.html`; default from `urlForApplication(toOpen:)` for `https`; opens with `open(_:withApplicationAt:configuration:)`, thrown error means false. Overlay the bar `.topTrailing` on the code view only, solid surface, `accessibilityLabel` and `help` set to the app name, globe `KitIcon` when `icon` is nil. Same two string keys and texts as Task 3.
- [ ] **Step 4: Run** `swift test --filter FeatureFilesTests`, then build the app and repeat Task 4 with Safari and one other browser. Expected: all pass.
- [ ] **Step 5: Commit** the files above: `feat(mac): open an HTML file in an installed browser from Files`

### Task 6: Code index and final gate

**Files:**
- Create: `.code_index/files-browser.md` (`win-files.md` and `core-desk-preview.md` are near the 8 KB limit)
- Modify: `.code_index/README.md` (one line under 100 bytes, it is at 8061 of 8192), `.code_index/lookup-native-win.md`, `.code_index/_meta.md`

- [ ] **Step 1: Write the module file**: entry points, main files, and the rules that must hold (secret files never served, URL must be the local server, save before open, host not installed in tests). List only files that exist; say so if Task 5 was not done.
- [ ] **Step 2: Run** `node scripts/index-check.mjs`. Expected: no dead path, no file over 8 KB.
- [ ] **Step 3: Run** `npm run qa -- --base=master` from the repo root in PowerShell. Expected: all pass.
- [ ] **Step 4: Commit** the four files: `docs(index): Files browser bar`
