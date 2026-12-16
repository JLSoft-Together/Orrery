import AppKit
import Synchronization
import XCTest
@preconcurrency import OrreryFFI
@testable import OrreryBridge

final class Seen: Sendable {
    private let items = Mutex<[String: Bool]>([:])
    func note(_ key: String) { items.withLock { $0[key] = Thread.isMainThread } }
    func onMain(_ key: String) -> Bool? { items.withLock { $0[key] } }
    var keys: Set<String> { items.withLock { Set($0.keys) } }
}

final class MacUiTests: XCTestCase {
    private func hooks(_ seen: Seen) -> MacUiHooks {
        var h = MacUiHooks(
            show: { seen.note("show") },
            settings: { seen.note("settings") },
            quit: { seen.note("quit") }
        )
        h.notice = { _ in seen.note("notice") }
        h.withdraw = { _ in seen.note("withdraw") }
        h.tray = { seen.note("tray") }
        h.toasts = { _ in seen.note("toasts") }
        h.badge = { _, _ in seen.note("badge") }
        h.attention = { _ in seen.note("attention") }
        h.background = { _ in seen.note("background") }
        h.confirm = { _ in seen.note("confirm"); return 1 }
        h.pick = { _ in seen.note("pick"); return ["/tmp/a"] }
        h.saveAs = { _ in seen.note("saveAs"); return "/tmp/b" }
        h.about = { seen.note("about") }
        h.revealPane = { _, _ in seen.note("revealPane") }
        h.workspaceChanged = { _ in seen.note("workspaceChanged") }
        return h
    }

    private func settle() async {
        for _ in 0..<5 {
            await MainActor.run {}
            try? await Task.sleep(nanoseconds: 20_000_000)
        }
    }

    private static let confirmReq = ConfirmDto(title: "t", detail: "d", buttons: ["a", "b"], cancel: 1, kind: .info)
    private static let pickReq = PickDto(title: nil, folder: false, multiple: false, start: nil, filters: [], createDirs: false)
    private static let saveReq = SaveAsDto(title: nil, start: nil, name: nil, filters: [])
    private static let noticeReq = NoticeDto(tag: "t", title: "x", body: "y", actions: [], reply: nil, link: nil, silent: false, persistent: false, dismiss: nil)

    func testEveryUiMethodHasAnImplementationAndTheListMatchesTheRustTrait() throws {
        let rust = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("core/crates/ffi-swift/src/ui.rs")
        let src = try String(contentsOf: rust, encoding: .utf8)
        let block = try XCTUnwrap(src.components(separatedBy: "pub trait HostUiCallback").dropFirst().first?.components(separatedBy: "\n}\n").first)
        let names = block.split(separator: "\n").compactMap { line -> String? in
            guard let r = line.range(of: "fn ") else { return nil }
            return String(line[r.upperBound...].prefix { $0 != "(" })
        }
        let camel = names.map { n -> String in
            let parts = n.split(separator: "_")
            return parts.first.map(String.init)! + parts.dropFirst().map { $0.capitalized }.joined()
        }
        XCTAssertEqual(Set(camel), Set(Self.covered), "trait HostUiCallback changed: add the method to MacUi + the test list")
        XCTAssertEqual(camel.count, Self.covered.count)
    }

    static let covered: [String] = [
        "emit", "isUiThread", "hasMain", "mainVisible", "showMain", "confirm", "pick", "saveAs", "notify", "withdraw",
        "badge", "attention", "trayRefresh", "clipboardText", "setClipboardText", "clipboardImagePng", "setClipboardImage",
        "windowBackground", "openUrl", "openPath", "reveal", "capture", "userDir", "resource", "loginItem",
        "readPageStorage", "quit", "fontInstalled", "windowFocused",
    ]

    func testUiCallbacksFromABackgroundThreadRunHooksOnMain() async {
        let seen = Seen()
        let pb = NSPasteboard(name: NSPasteboard.Name("orrery.test.\(UUID().uuidString)"))
        let ui = MacUi(hooks: hooks(seen), pasteboard: pb)
        let results = await Task.detached { () -> [String] in
            var out: [String] = []
            ui.emit(target: .main, event: "ccm:toasts", payloadJson: "{\"toasts\":[]}")
            ui.showMain()
            out.append("confirm=\(String(describing: ui.confirm(req: Self.confirmReq)))")
            out.append("pick=\(String(describing: ui.pick(req: Self.pickReq)))")
            out.append("saveAs=\(String(describing: ui.saveAs(req: Self.saveReq)))")
            ui.notify(notice: Self.noticeReq)
            ui.withdraw(tag: "t")
            ui.badge(count: 3, attention: true)
            ui.attention(kind: .critical)
            ui.trayRefresh()
            ui.windowBackground(hex: "#000000")
            ui.quit(restart: false)
            out.append("clipSet=\(ui.setClipboardText(text: "orrery-test"))")
            out.append("clip=\(String(describing: ui.clipboardText()))")
            out.append("png=\(String(describing: ui.clipboardImagePng()))")
            return out
        }.value
        await settle()
        XCTAssertTrue(results.contains("confirm=Optional(1)"))
        XCTAssertTrue(results.contains("pick=Optional([\"/tmp/a\"])"))
        XCTAssertTrue(results.contains("saveAs=Optional(\"/tmp/b\")"))
        XCTAssertTrue(results.contains("clipSet=true"))
        XCTAssertTrue(results.contains("clip=Optional(\"orrery-test\")"))
        for key in ["toasts", "show", "confirm", "pick", "saveAs", "notice", "withdraw", "badge", "attention", "tray", "background", "quit"] {
            XCTAssertEqual(seen.onMain(key), true, "\(key) must run on the main thread (T4)")
        }
    }

    func testPathAndUrlActionsRejectBadInputWithoutTouchingTheSystem() async {
        let ui = MacUi(hooks: hooks(Seen()), pasteboard: NSPasteboard(name: NSPasteboard.Name("orrery.test.\(UUID().uuidString)")))
        let r = await Task.detached { () -> [Bool] in
            [
                ui.openUrl(url: "file:///etc/passwd"),
                ui.openUrl(url: "not a url"),
                ui.openPath(path: "/definitely/not/here"),
                ui.reveal(path: "/definitely/not/here"),
                ui.fontInstalled(family: "No Such Family 9f2"),
                ui.setClipboardImage(bytes: Data([1, 2, 3])),
            ]
        }.value
        XCTAssertEqual(r, [false, false, false, false, false, false])
    }

    func testPlainGettersAndStateFromABackgroundThread() async {
        let ui = MacUi(hooks: hooks(Seen()), pasteboard: NSPasteboard(name: NSPasteboard.Name("orrery.test.\(UUID().uuidString)")))
        ui.setWindow(visible: true, focused: false)
        let r = await Task.detached { () -> (Bool, Bool, Bool, Bool, String?, String?, Data?, String?) in
            (ui.isUiThread(), ui.hasMain(), ui.mainVisible(), ui.windowFocused(), ui.userDir(dir: .home), ui.resource(rel: "../x"), ui.capture(what: .mainWindow), ui.readPageStorage(deadlineMs: 10))
        }.value
        XCTAssertEqual(r.0, false)
        XCTAssertTrue(r.1)
        XCTAssertTrue(r.2)
        XCTAssertFalse(r.3)
        XCTAssertEqual(r.4, FileManager.default.homeDirectoryForCurrentUser.path)
        XCTAssertNil(r.5)
        XCTAssertNil(r.6)
        XCTAssertNil(r.7)
        let onMain = await Task.detached { ui.isUiThread() }.value
        XCTAssertFalse(onMain)
        let loginOnMain = await Task.detached { MainHop.run { Thread.isMainThread } }.value
        XCTAssertTrue(loginOnMain)
    }

    func testEffectsRunOnMainFromABackgroundThread() async {
        let seen = Seen()
        let fx = MacEffects(hooks: hooks(seen))
        await Task.detached {
            fx.focusWindow()
            fx.revealPane(paneKey: "k", focus: true)
            fx.workspaceChanged(rev: 4)
            fx.openDialog(dialog: .settings(page: nil))
            fx.openDialog(dialog: .about)
            fx.openDialog(dialog: .confirm(req: Self.confirmReq))
        }.value
        await settle()
        for key in ["show", "revealPane", "workspaceChanged", "settings", "about", "confirm"] {
            XCTAssertEqual(seen.onMain(key), true, "\(key) must run on the main thread")
        }
    }

    func testDialogIndexFallsBackToCancel() {
        XCTAssertEqual(MacDialogs.index(0, count: 2, cancel: 1), 0)
        XCTAssertEqual(MacDialogs.index(1, count: 2, cancel: 0), 1)
        XCTAssertEqual(MacDialogs.index(5, count: 2, cancel: 1), 1)
        XCTAssertEqual(MacDialogs.index(-1000, count: 2, cancel: 1), 1)
    }

    func testUserDirsAndContentTypes() {
        XCTAssertEqual(MacDialogs.userDir(.home), FileManager.default.homeDirectoryForCurrentUser.path)
        XCTAssertNotNil(MacDialogs.userDir(.download))
        XCTAssertEqual(MacDialogs.contentTypes([.init(name: "img", extensions: ["png", "*"])]).count, 1)
    }

    func testBootErrorsMapFromFfiErrors() {
        XCTAssertEqual(CoreBootError(OrreryError.PortInUse), .portInUse)
        XCTAssertEqual(CoreBootError(OrreryError.Start(reason: "x")), .start("x"))
        XCTAssertEqual(CoreBootError(OrreryError.Config(reason: "y")), .config("y"))
        XCTAssertEqual(CoreBootError(OrreryError.Unavailable(reason: "z")), .unavailable("z"))
        struct Other: Error {}
        XCTAssertEqual(CoreBootError(Other()), .start("Other"))
    }
}
