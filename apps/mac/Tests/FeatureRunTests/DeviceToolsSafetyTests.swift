import XCTest
import OrreryBridge
@testable import FeatureRun

final class GateChannels: Channels, @unchecked Sendable {
    private let lock = NSLock()
    private var held: [CheckedContinuation<Result<JSONValue, ChannelError>, Never>] = []
    private var log: [(String, [JSONValue])] = []
    private let gated: String
    private let reply: JSONValue
    let arrived: AsyncStream<Void>
    private let signal: AsyncStream<Void>.Continuation

    init(gated: String, reply: JSONValue) {
        self.gated = gated
        self.reply = reply
        var c: AsyncStream<Void>.Continuation!
        arrived = AsyncStream { c = $0 }
        signal = c
    }

    var calls: [(String, [JSONValue])] { lock.withLock { log } }

    func release() {
        let all = lock.withLock { () -> [CheckedContinuation<Result<JSONValue, ChannelError>, Never>] in
            let h = held
            held = []
            return h
        }
        for c in all { c.resume(returning: .success(reply)) }
    }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        lock.withLock { log.append((channel, args)) }
        if channel == gated {
            return await withCheckedContinuation { c in
                lock.withLock { held.append(c) }
                signal.yield()
            }
        }
        return .success(.object(["ok": .bool(true), "path": .string("/"), "entries": .array([]), "skipped": .number(0)]))
    }
}

@MainActor
final class DeviceToolsSafetyTests: XCTestCase {
    private func suite() -> UserDefaults { UserDefaults(suiteName: "devtools-safety-\(UUID().uuidString)")! }

    private func listing(_ names: [String]) -> JSONValue {
        .object(["ok": .bool(true), "path": .string("/"), "skipped": .number(0), "entries": .array(names.map {
            .object(["name": .string($0), "kind": .string("file"), "size": .number(1), "modified": .null])
        })])
    }

    func testDeleteUsesListedPkgNotTypedPkg() async {
        let fake = FakeChannels(["ccm:devfs-list": listing(["a.txt"]), "ccm:devfs-delete": .object(["ok": .bool(true)])])
        let m = DeviceFilesModel(id: "abc", hub: ChannelHub(channels: fake), defaults: suite())
        await m.switchScope(.app)
        m.pkg = "com.first.app"
        await m.load()
        let entry = m.state.value!.entries[0]
        m.pending = .delete(entry)
        m.pkg = "com.other.app"
        XCTAssertNil(m.pending)
        XCTAssertNil(m.state.value)
        XCTAssertFalse(m.writable)
        m.pending = .delete(entry)
        await m.confirm()
        XCTAssertEqual(fake.called("ccm:devfs-delete"), 0)
        m.newFolder = "x"
        await m.makeFolder()
        XCTAssertEqual(fake.called("ccm:devfs-mkdir"), 0)
    }

    func testDeleteTargetsListedScope() async {
        let fake = FakeChannels(["ccm:devfs-list": listing(["a.txt"]), "ccm:devfs-delete": .object(["ok": .bool(true)])])
        let m = DeviceFilesModel(id: "abc", hub: ChannelHub(channels: fake), defaults: suite())
        await m.switchScope(.app)
        m.pkg = "com.first.app"
        await m.load()
        XCTAssertEqual(m.listed, FsListed(scope: .app, pkg: "com.first.app", path: "/"))
        m.pending = .delete(m.state.value!.entries[0])
        await m.confirm()
        let call = fake.calls.first { $0.0 == "ccm:devfs-delete" }
        XCTAssertEqual(call?.1[1], .object(["kind": .string("app"), "pkg": .string("com.first.app")]))
        XCTAssertEqual(call?.1[2], .string("/a.txt"))
    }

    func testStaleListResponseIgnoredAfterSwitchScope() async {
        let gate = GateChannels(gated: "ccm:devfs-list", reply: listing(["stale.txt"]))
        let m = DeviceFilesModel(id: "abc", hub: ChannelHub(channels: gate), defaults: suite())
        let task = Task { @MainActor in await m.load() }
        for await _ in gate.arrived.prefix(1) {}
        await m.switchScope(.app)
        gate.release()
        await task.value
        XCTAssertEqual(m.scope, .app)
        XCTAssertNil(m.state.value)
        XCTAssertNil(m.listed)
    }

    func testToolIntIsSafe() {
        XCTAssertEqual(ToolInt.safe(.nan), 0)
        XCTAssertEqual(ToolInt.safe(.infinity), Int.max)
        XCTAssertEqual(ToolInt.safe(-.infinity), Int.min)
        XCTAssertEqual(ToolInt.safe(1e300), Int.max)
        XCTAssertEqual(ToolInt.safe(42.9), 42)
        XCTAssertEqual(ToolInt.count(-5), 0)
        XCTAssertEqual(ToolInt.count(.nan), 0)
    }

    func testParsersSurviveNonFiniteNumbers() {
        let v: JSONValue = .object(["path": .string("/"), "skipped": .number(.infinity), "entries": .array([])])
        XCTAssertEqual(DeviceFilesModel.listing(v).skipped, Int.max)
        let s: JSONValue = .object(["sdk": .number(.nan), "fontScale": .number(1), "animationsOff": .bool(false)])
        XCTAssertEqual(DeviceUiTestModel.parse(s).sdk, 0)
    }

    func testSensitivePrefMask() {
        XCTAssertTrue(PrefMask.isSensitive("AuthToken"))
        XCTAssertTrue(PrefMask.isSensitive("api_KEY"))
        XCTAssertTrue(PrefMask.isSensitive("user_password"))
        XCTAssertTrue(PrefMask.isSensitive("client_Secret"))
        XCTAssertFalse(PrefMask.isSensitive("theme"))
        XCTAssertTrue(PrefEntry(key: "tokenX", type: "string", value: "v").sensitive)
    }

    func testUiTestLoadAndWriteShareGeneration() async {
        let state: JSONValue = .object(["fontScale": .number(1), "animationsOff": .bool(false), "locale": .object([:]), "changed": .array([])])
        let gate = GateChannels(gated: "ccm:dev-ui-set", reply: .object(["ok": .bool(true), "state": .object(["fontScale": .number(1.5), "animationsOff": .bool(false), "locale": .object([:]), "changed": .array([])])]))
        let m = DeviceUiTestModel(id: "abc", hub: ChannelHub(channels: gate), defaults: suite())
        m.state = .ready(DeviceUiTestModel.parse(state))
        let w = Task { @MainActor in await m.set(.fontScale(1.5)) }
        for await _ in gate.arrived.prefix(1) {}
        await m.load()
        gate.release()
        await w.value
        XCTAssertFalse(m.working)
        XCTAssertNotEqual(m.state.value?.fontScale, 1.5)
    }

    func testWipeSendsOnlyAvdStartWithWipe() async {
        let fake = FakeChannels(["ccm:avd-start": .object(["ok": .bool(true)])])
        let m = DevicesModel(hub: ChannelHub(channels: fake))
        await m.wipeAvd("Pixel_8")
        XCTAssertEqual(fake.calls.filter { $0.0 == "ccm:avd-start" }.map(\.1), [[.string("Pixel_8"), .string("wipe")]])
        XCTAssertEqual(fake.called("ccm:avd-stop"), 0)
    }
}
