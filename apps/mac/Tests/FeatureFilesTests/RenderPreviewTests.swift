import XCTest
import AppKit
import SwiftUI
import Synchronization
import SnapshotTesting
import OrreryBridge
@testable import OrreryUI
@testable import FeatureFiles

private final class RenderFake: Channels, @unchecked Sendable {
    private struct State {
        var replies: [String: JSONValue] = [:]
        var held: Set<String> = []
        var waiting: [String: [CheckedContinuation<JSONValue, Never>]] = [:]
        var log: [(String, [JSONValue])] = []
    }

    private let state = Mutex(State())

    func set(_ channel: String, _ v: JSONValue) { state.withLock { $0.replies[channel] = v } }
    func hold(_ channel: String, _ on: Bool = true) {
        state.withLock { s in
            if on { s.held.insert(channel) } else { s.held.remove(channel) }
        }
    }
    func holding(_ channel: String) -> Int { state.withLock { $0.waiting[channel]?.count ?? 0 } }
    func sent(_ channel: String) -> [[JSONValue]] { state.withLock { $0.log.filter { $0.0 == channel }.map(\.1) } }
    var channels: [String] { state.withLock { $0.log.map(\.0) } }

    func release(_ channel: String, _ v: JSONValue) {
        let c = state.withLock { s in s.waiting[channel]?.isEmpty == false ? s.waiting[channel]?.removeFirst() : nil }
        c?.resume(returning: v)
    }

    func releaseAll() {
        let all = state.withLock { s in
            let out = s.waiting.values.flatMap { $0 }
            s.waiting = [:]
            return out
        }
        for c in all { c.resume(returning: .null) }
    }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        let v: JSONValue = await withCheckedContinuation { c in
            let now = state.withLock { s -> JSONValue? in
                s.log.append((channel, args))
                if s.held.contains(channel) {
                    s.waiting[channel, default: []].append(c)
                    return nil
                }
                return s.replies[channel] ?? .null
            }
            if let now { c.resume(returning: now) }
        }
        return .success(v)
    }
}

private func obj(_ v: [String: JSONValue]) -> JSONValue { .object(v) }

private func installReply(available: Bool = true, installed: Bool = true, size: Double = 412_000_000, download: Double = 211_000_000) -> JSONValue {
    obj(["available": .bool(available), "installed": .bool(installed), "sizeBytes": .number(installed ? size : 0), "downloadBytes": .number(download)])
}

private func statusReply(_ bundle: String = "ready", jar: Bool = true, jdk: String? = nil, pct: Double? = nil, code: String? = nil) -> JSONValue {
    var b: [String: JSONValue] = ["state": .string(bundle)]
    if let pct { b["pct"] = .number(pct) }
    if let code { b["code"] = .string(code) }
    let java: JSONValue = jdk.map { obj(["ok": .bool(false), "code": .string($0)]) } ?? obj(["ok": .bool(true)])
    return obj(["bundle": obj(b), "jar": .bool(jar), "jdk": java])
}

private func rendered(_ width: Int = 540, url: String? = "http://127.0.0.1:1/t/a.png") -> JSONValue {
    obj([
        "ok": .bool(true), "width": .number(Double(width)), "height": .number(1200), "renderMs": .number(87),
        "pngUrl": url.map { .string($0) } ?? .null, "frameworkOnly": .bool(true),
        "diagnostics": .array([obj(["severity": .string("warning"), "message": .string("Missing font: demo")])]),
    ])
}

private func picture(_ width: Int = 270, _ height: Int = 600) -> Data {
    let rep = NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: width, pixelsHigh: height, bitsPerSample: 8, samplesPerPixel: 4,
        hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0
    )!
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    NSColor(deviceRed: 0.95, green: 0.95, blue: 0.97, alpha: 1).setFill()
    NSRect(x: 0, y: 0, width: width, height: height).fill()
    NSColor(deviceRed: 0.25, green: 0.45, blue: 0.85, alpha: 1).setFill()
    NSRect(x: 0, y: height - height / 8, width: width, height: height / 8).fill()
    NSGraphicsContext.restoreGraphicsState()
    return rep.representation(using: .png, properties: [:])!
}

@MainActor
private func until(_ what: String = "condition", file: StaticString = #filePath, line: UInt = #line, _ ok: () -> Bool) async {
    for _ in 0..<1000 where !ok() { try? await Task.sleep(for: .milliseconds(5)) }
    XCTAssertTrue(ok(), what, file: file, line: line)
}

@MainActor
private struct Rig {
    let fake = RenderFake()
    let hub: ChannelHub
    let root: URL
    let file: String
    let model: RenderPreviewModel

    init(_ relative: String = "app/src/main/res/layout/main.xml", kind: RenderKind = .layout, data: Data = picture()) throws {
        root = FileManager.default.temporaryDirectory.appendingPathComponent("render-\(UUID().uuidString)", isDirectory: true)
        let url = root.appendingPathComponent(relative)
        try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try "<LinearLayout/>".write(to: url, atomically: true, encoding: .utf8)
        file = url.path
        hub = ChannelHub(channels: fake)
        model = RenderPreviewModel(root: root.path, path: url.path, kind: kind, hub: hub, fetch: { _ in data })
        fake.set("ccm:layout-install-status", installReply())
        fake.set("ccm:layout-status", statusReply())
        fake.set("ccm:layout-render", rendered())
    }

    func missing() {
        fake.set("ccm:layout-install-status", installReply(installed: false))
        fake.set("ccm:layout-status", statusReply("missing"))
    }

    func bundle(_ state: String, pct: Double? = nil, code: String? = nil) {
        var status: [String: JSONValue] = ["state": .string(state)]
        if let pct { status["pct"] = .number(pct) }
        if let code { status["code"] = .string(code) }
        hub.emit(ChannelEvent(name: ChannelEventBridge.layoutEvent, payload: obj(["type": .string("bundle"), "status": obj(status)])))
    }

    func done() {
        model.close()
        fake.releaseAll()
        try? FileManager.default.removeItem(at: root)
    }
}

@MainActor
final class RenderPreviewTests: XCTestCase {
    func testRulesChooseFilesAndBuildRequests() {
        XCTAssertEqual(RenderRules.kind("/p/app/src/main/res/layout-land/a.xml"), .layout)
        XCTAssertEqual(RenderRules.kind("/p/res/drawable-night-v24/a.XML"), .drawable)
        XCTAssertEqual(RenderRules.kind("/p/res/mipmap-anydpi-v26/a.xml"), .drawable)
        XCTAssertEqual(RenderRules.kind("/p/res/color/a.xml"), .drawable)
        XCTAssertNil(RenderRules.kind("/p/res/values/strings.xml"))
        XCTAssertNil(RenderRules.kind("/p/layout/a.xml"))
        XCTAssertTrue(RenderRules.isImage("/p/res/drawable/a.9.png"))
        XCTAssertTrue(RenderRules.isImage("/p/a.webp"))
        var options = RenderOptions()
        options.night = true
        options.locale = "vi"
        let layout = RenderRules.args(.layout, file: "/p/a.xml", text: "<a/>", options: options)[0]
        XCTAssertEqual(layout["device"]?["density"]?.int, 420)
        XCTAssertEqual(layout["scale"]?.number, 0.5)
        XCTAssertEqual(layout["locale"]?.string, "vi")
        XCTAssertEqual(layout["night"]?.bool, true)
        let drawable = RenderRules.args(.drawable, file: "/p/d.xml", text: "<a/>", options: options)[0]
        XCTAssertEqual(drawable["width"]?.int, 1080)
        XCTAssertNil(drawable["device"])
        XCTAssertNil(drawable["locale"])
        XCTAssertEqual(RenderRules.installErrorKey("daemon-network"), "m15.install.err.network")
        XCTAssertEqual(RenderRules.installErrorKey("sha256-mismatch"), "m15.install.err.integrity")
        XCTAssertEqual(RenderSwatch(id: 0, state: "", color: "#80ff0000").rgba?.a ?? 0, 128.0 / 255, accuracy: 0.001)
        XCTAssertTrue(PreviewImage.isLoopback(URL(string: "http://127.0.0.1:9/a.png")!))
        XCTAssertFalse(PreviewImage.isLoopback(URL(string: "https://example.com/a.png")!))
        XCTAssertFalse(PreviewImage.isLoopback(URL(string: "file:///etc/hosts")!))
    }

    func testImageFilesAreReadOnlyInsideTheProject() async throws {
        let rig = try Rig()
        defer { rig.done() }
        let inside = rig.root.appendingPathComponent("a.png")
        try picture(40, 20).write(to: inside)
        guard case .ready(let shot) = await PreviewImage.file(inside.path, root: rig.root.path) else { return XCTFail("not read") }
        XCTAssertEqual([shot.width, shot.height], [40, 20])
        let outside = FileManager.default.temporaryDirectory.appendingPathComponent("out-\(UUID().uuidString).png")
        try picture(4, 4).write(to: outside)
        defer { try? FileManager.default.removeItem(at: outside) }
        let link = rig.root.appendingPathComponent("link.png")
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: outside)
        for path in [outside.path, link.path, rig.root.path + "/../\(outside.lastPathComponent)"] {
            guard case .outside = await PreviewImage.file(path, root: rig.root.path) else { return XCTFail("read \(path)") }
        }
        let big = rig.root.appendingPathComponent("big.png")
        try Data(count: PreviewImage.maxBytes + 1).write(to: big)
        guard case .tooLarge = await PreviewImage.file(big.path, root: rig.root.path) else { return XCTFail("too large") }
    }

    func testRendersWithTheShownText() async throws {
        let rig = try Rig()
        defer { rig.done() }
        await rig.model.show("<FrameLayout/>")
        XCTAssertEqual(rig.model.phase, .ready)
        XCTAssertEqual(rig.model.image?.width, 270)
        XCTAssertEqual(rig.model.result?.flags, ["frameworkOnly"])
        XCTAssertEqual(rig.fake.sent("ccm:layout-render").first?.first?["text"]?.string, "<FrameLayout/>")
        var options = rig.model.options
        options.night = true
        await rig.model.set(options)
        XCTAssertEqual(rig.fake.sent("ccm:layout-render").last?.first?["night"]?.bool, true)
    }

    func testOutsideAndOversizedFilesNeverReachTheRenderer() async throws {
        let rig = try Rig()
        defer { rig.done() }
        let other = RenderPreviewModel(root: rig.root.appendingPathComponent("app/src/main/res/drawable").path, path: rig.file, kind: .layout, hub: rig.hub)
        await other.show("<a/>")
        XCTAssertEqual(other.phase, .outside)
        await rig.model.show(String(repeating: "a", count: RenderRules.maxSourceBytes + 1))
        XCTAssertEqual(rig.model.phase, .tooLarge)
        XCTAssertEqual(rig.fake.channels, [])
    }

    func testMissingRendererKitOffersNoDownload() async throws {
        let rig = try Rig()
        defer { rig.done() }
        rig.fake.set("ccm:layout-install-status", installReply(available: false, installed: false))
        rig.fake.set("ccm:layout-status", statusReply("missing", jar: false))
        await rig.model.show("<a/>")
        XCTAssertEqual(rig.model.phase, .unavailable)
        await rig.model.download()
        XCTAssertEqual(rig.fake.sent("ccm:layout-download").count, 0)
    }

    func testNothingDownloadsWithoutAClickAndADeclinedConfirmStaysNotInstalled() async throws {
        let rig = try Rig()
        defer { rig.done() }
        rig.missing()
        await rig.model.show("<a/>")
        XCTAssertEqual(rig.model.phase, .notInstalled)
        XCTAssertEqual(rig.model.renderer.downloadBytes, 211_000_000)
        XCTAssertEqual(rig.fake.sent("ccm:layout-download").count, 0)
        rig.fake.set("ccm:layout-download", obj(["state": .string("cancelled")]))
        await rig.model.download()
        XCTAssertEqual(rig.model.phase, .notInstalled)
        XCTAssertEqual(rig.fake.sent("ccm:layout-render").count, 0)
    }

    func testDownloadProgressThenRender() async throws {
        let rig = try Rig()
        defer { rig.done() }
        rig.missing()
        await rig.model.show("<a/>")
        rig.fake.hold("ccm:layout-download")
        let job = Task { await rig.model.download() }
        await until("confirming") { rig.fake.holding("ccm:layout-download") == 1 }
        XCTAssertEqual(rig.model.phase, .confirming)
        rig.model.stallDeadline = .milliseconds(30)
        rig.bundle("downloading", pct: 41)
        XCTAssertEqual(rig.model.phase, .downloading(41))
        await until("stalled") { rig.model.stalled }
        rig.fake.set("ccm:layout-install-status", installReply())
        rig.fake.set("ccm:layout-status", statusReply())
        rig.fake.release("ccm:layout-download", obj(["state": .string("ready")]))
        await job.value
        XCTAssertEqual(rig.model.phase, .ready)
        XCTAssertFalse(rig.model.stalled)
    }

    func testADownloadStartedElsewhereIsPickedUpFromEvents() async throws {
        let rig = try Rig()
        defer { rig.done() }
        rig.fake.set("ccm:layout-status", statusReply("downloading", pct: 12))
        await rig.model.show("<a/>")
        XCTAssertEqual(rig.model.phase, .downloading(12))
        rig.fake.set("ccm:layout-status", statusReply())
        rig.bundle("ready")
        await until("rendered") { rig.model.phase == .ready }
    }

    func testDownloadFailureCanBeRetried() async throws {
        let rig = try Rig()
        defer { rig.done() }
        rig.missing()
        await rig.model.show("<a/>")
        rig.fake.set("ccm:layout-download", obj(["state": .string("error"), "code": .string("daemon-network")]))
        await rig.model.download()
        XCTAssertEqual(rig.model.phase, .installFailed("daemon-network"))
        await rig.model.retry()
        XCTAssertEqual(rig.model.phase, .notInstalled)
    }

    func testJavaMissingDeniedAndRenderErrors() async throws {
        let rig = try Rig()
        defer { rig.done() }
        rig.fake.set("ccm:layout-status", statusReply(jdk: "jdk-old"))
        await rig.model.show("<a/>")
        XCTAssertEqual(rig.model.phase, .javaMissing("jdk-old"))
        rig.fake.set("ccm:layout-status", statusReply())
        rig.fake.set("ccm:layout-render", obj(["ok": .bool(false), "code": .string("crashed"), "detail": .string("boom")]))
        await rig.model.retry()
        XCTAssertEqual(rig.model.phase, .failed(code: "crashed", detail: "boom"))
        rig.fake.set("ccm:layout-render", obj(["ok": .bool(false), "code": .string("denied")]))
        await rig.model.retry()
        XCTAssertEqual(rig.model.phase, .denied)
        rig.fake.set("ccm:request-access", .bool(true))
        rig.fake.set("ccm:layout-render", rendered())
        await rig.model.allowAccess()
        XCTAssertEqual(rig.model.phase, .ready)
    }

    func testARendererRemovedElsewhereGoesBackToNotInstalled() async throws {
        let rig = try Rig()
        defer { rig.done() }
        rig.fake.set("ccm:layout-render", obj(["ok": .bool(false), "code": .string("bundle-missing")]))
        await rig.model.show("<a/>")
        XCTAssertEqual(rig.model.phase, .notInstalled)
    }

    func testAnUnreadablePictureIsAnError() async throws {
        let rig = try Rig(data: Data("nope".utf8))
        defer { rig.done() }
        await rig.model.show("<a/>")
        XCTAssertEqual(rig.model.phase, .failed(code: "image", detail: ""))
    }

    func testTimeoutThenLateReplyIsDropped() async throws {
        let rig = try Rig()
        defer { rig.done() }
        rig.model.renderDeadline = .milliseconds(40)
        rig.fake.hold("ccm:layout-render")
        await rig.model.show("<a/>")
        XCTAssertEqual(rig.model.phase, .failed(code: "timeout", detail: ""))
        rig.fake.release("ccm:layout-render", rendered())
        try await Task.sleep(for: .milliseconds(30))
        XCTAssertNil(rig.model.result)
    }

    func testStatusTimeoutIsAnError() async throws {
        let rig = try Rig()
        defer { rig.done() }
        rig.model.statusDeadline = .milliseconds(40)
        rig.fake.hold("ccm:layout-status")
        await rig.model.show("<a/>")
        XCTAssertEqual(rig.model.phase, .failed(code: "timeout", detail: ""))
    }

    func testAnOlderRenderNeverReplacesANewerOne() async throws {
        let rig = try Rig()
        defer { rig.done() }
        rig.fake.hold("ccm:layout-render")
        let first = Task { await rig.model.show("<a/>") }
        await until("first") { rig.fake.holding("ccm:layout-render") == 1 }
        let second = Task { await rig.model.show("<b/>") }
        await until("second") { rig.fake.holding("ccm:layout-render") == 2 }
        rig.fake.release("ccm:layout-render", rendered(111))
        await first.value
        XCTAssertNil(rig.model.result)
        rig.fake.release("ccm:layout-render", rendered(222))
        await second.value
        XCTAssertEqual(rig.model.result?.width, 222)
    }

    func testClosingDropsTheReplyAndTheListener() async throws {
        let rig = try Rig()
        defer { rig.done() }
        rig.fake.hold("ccm:layout-render")
        let job = Task { await rig.model.show("<a/>") }
        await until("held") { rig.fake.holding("ccm:layout-render") == 1 }
        rig.model.close()
        rig.fake.release("ccm:layout-render", rendered())
        await job.value
        XCTAssertNil(rig.model.result)
        rig.bundle("downloading", pct: 5)
        XCTAssertNotEqual(rig.model.phase, .downloading(5))
    }

    func testRemovingTheRendererAsksOnceAndReportsBusy() async throws {
        let rig = try Rig()
        defer { rig.done() }
        await rig.model.show("<a/>")
        rig.model.askRemove = true
        rig.fake.set("ccm:layout-uninstall", obj(["ok": .bool(false), "code": .string("busy")]))
        await rig.model.remove()
        XCTAssertEqual(rig.model.removeNote, "m15.remove.busy")
        XCTAssertFalse(rig.model.askRemove)
        rig.fake.set("ccm:layout-uninstall", obj(["ok": .bool(true)]))
        rig.missing()
        await rig.model.remove()
        XCTAssertEqual(rig.model.phase, .notInstalled)
        XCTAssertNil(rig.model.image)
        XCTAssertFalse(rig.model.renderer.installed)
    }
}

@MainActor
final class RenderPreviewSnapshotTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    private func host<V: View>(_ theme: ThemeId, size: CGSize, _ content: V) -> NSView {
        let suite = UserDefaults(suiteName: "render-\(UUID().uuidString)")!
        suite.set("system", forKey: "ccm.font.ui")
        suite.set("system", forKey: "ccm.font.code")
        let store = ThemeStore(defaults: suite, override: theme.rawValue, osReducedMotion: true)
        let root = content
            .frame(width: size.width, height: size.height, alignment: .topLeading)
            .kitSurface(.surface)
            .environment(store)
            .environment(\.displayScale, 2)
            .environment(\.colorScheme, store.palette.isDark ? .dark : .light)
        let view = NSHostingView(rootView: root)
        view.appearance = NSAppearance(named: store.palette.isDark ? .darkAqua : .aqua)
        view.frame = CGRect(origin: .zero, size: size)
        view.layoutSubtreeIfNeeded()
        return view
    }

    private func snap<V: View>(_ name: String, size: CGSize, fn: String = #function, _ content: V) {
        for theme in [ThemeId.orreryDark, .orreryLight] {
            assertSnapshot(of: host(theme, size: size, content), as: .image(precision: 0.99, perceptualPrecision: 0.98), named: "\(name)-\(theme.rawValue)", testName: fn)
        }
    }

    func testNotInstalled() async throws {
        let rig = try Rig()
        defer { rig.done() }
        rig.missing()
        await rig.model.show("<a/>")
        snap("missing", size: CGSize(width: 420, height: 460), RenderPreviewContent(model: rig.model))
    }

    func testFlutterList() async {
        let fake = RenderFake()
        fake.set("ccm:fwp-scan", obj([
            "flutter": .bool(true), "root": .string("/demo"),
            "entries": .array([
                obj(["id": .string("a"), "file": .string("lib/card.dart"), "line": .number(12), "symbol": .string("demoCard"), "label": .string("Demo card")]),
                obj(["id": .string("b"), "file": .string("lib/list.dart"), "line": .number(8), "symbol": .string("demoList"), "label": .string("Demo list"), "skipped": .string("needs arguments")]),
            ]),
        ]))
        fake.set("ccm:run-devices", .array([obj(["id": .string("emulator-5554"), "name": .string("Demo Pixel"), "state": .string("ready")])]))
        let model = FlutterPreviewModel(hub: ChannelHub(channels: fake))
        await model.load("/demo/lib/card.dart")
        snap("flutter", size: CGSize(width: 420, height: 460), FlutterPreviewContent(model: model, path: "/demo/lib/card.dart"))
        model.close()
    }

    func testRendered() async throws {
        let rig = try Rig()
        defer { rig.done() }
        await rig.model.show("<a/>")
        snap("ready", size: CGSize(width: 420, height: 620), RenderPreviewContent(model: rig.model))
    }
}
