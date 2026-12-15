import Foundation
import OrreryFFI
import XCTest

final class Ui: HostUiCallback, @unchecked Sendable {
    let lock = NSLock()
    var events: [String] = []

    func emit(target: TargetDto, event: String, payloadJson: String) {
        lock.lock()
        events.append(event)
        lock.unlock()
    }
    func isUiThread() -> Bool { Thread.isMainThread }
    func hasMain() -> Bool { false }
    func mainVisible() -> Bool { false }
    func showMain() {}
    func confirm(req: ConfirmDto) -> UInt32? { nil }
    func pick(req: PickDto) -> [String]? { nil }
    func saveAs(req: SaveAsDto) -> String? { nil }
    func notify(notice: NoticeDto) {}
    func withdraw(tag: String) {}
    func badge(count: UInt32, attention: Bool) {}
    func attention(kind: AttentionDto) {}
    func trayRefresh() {}
    func clipboardText() -> String? { nil }
    func setClipboardText(text: String) -> Bool { false }
    func clipboardImagePng() -> Data? { nil }
    func setClipboardImage(bytes: Data) -> Bool { false }
    func windowBackground(hex: String) {}
    func openUrl(url: String) -> Bool { false }
    func openPath(path: String) -> Bool { false }
    func reveal(path: String) -> Bool { false }
    func capture(what: CaptureDto) -> Data? { nil }
    func userDir(dir: UserDirDto) -> String? { nil }
    func resource(rel: String) -> String? { nil }
    func loginItem(set: Bool?) -> Bool? { nil }
    func readPageStorage(deadlineMs: UInt64) -> String? { nil }
    func quit(restart: Bool) {}
    func fontInstalled(family: String) -> Bool { false }
    func windowFocused() -> Bool { false }
}

final class Fx: UiEffectsCallback, @unchecked Sendable {
    func focusWindow() {}
    func revealPane(paneKey: String, focus: Bool) {}
    func openDialog(dialog: NativeDialogDto) {}
    func workspaceChanged(rev: UInt64) {}
}

final class Frames: VmObserver, @unchecked Sendable {
    let lock = NSLock()
    var frames: [FrameDto] = []

    func onFrame(frame: FrameDto) {
        lock.lock()
        frames.append(frame)
        lock.unlock()
    }
}

final class SmokeTests: XCTestCase {
    func testPrepareAttachWebBootAndShutdown() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-ffi-smoke-\(ProcessInfo.processInfo.processIdentifier)")
        try? FileManager.default.removeItem(at: dir)
        setenv("CCM_DATA_DIR", dir.path, 1)
        setenv("CCM_PORT", "0", 1)
        logLine(level: "info", tag: "mac", text: "smoke start")
        let core = try await corePrepare(cfg: HostConfigDto(version: "9.9.9", args: []))
        XCTAssertEqual(URL(fileURLWithPath: core.dataDir()).standardizedFileURL.path, dir.standardizedFileURL.path)
        core.attach(ui: Ui(), fx: Fx())
        let boot = try XCTUnwrap(core.webBoot(slot: "app"))
        XCTAssertTrue(boot.url.hasPrefix("http://127.0.0.1:"))
        XCTAssertTrue(boot.url.hasSuffix("&embed=app"))
        XCTAssertTrue(boot.initScript.contains("__ccmShell"))
        XCTAssertNil(core.webBoot(slot: "pane"))
        let frames = Frames()
        core.vm().start(observer: frames)
        XCTAssertEqual(frames.frames.count, 1)
        XCTAssertEqual(frames.frames.first?.rev, 0)
        XCTAssertEqual(frames.frames.first?.full, true)
        XCTAssertEqual(frames.frames.first?.terminals, [])
        core.shutdown()
        core.shutdown()
        try? FileManager.default.removeItem(at: dir)
    }

    func testBadArgsDoNotCrash() async {
        setenv("CCM_PORT", "notaport", 1)
        do {
            _ = try await corePrepare(cfg: HostConfigDto(version: "9.9.9", args: []))
            XCTFail("expected a config error")
        } catch let e as OrreryError {
            if case .Config = e {} else { XCTFail("\(e)") }
        } catch {
            XCTFail("\(error)")
        }
        setenv("CCM_PORT", "0", 1)
    }
}
