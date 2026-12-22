import Foundation
import Observation
import OrreryBridge
import OrreryUI

@MainActor
@Observable
public final class DevicesModel {
    public internal(set) var snap: Load<DevSnapshot> = .idle
    public private(set) var avds: Load<[AvdInfo]> = .idle
    public private(set) var rows: [DeviceRow] = []
    public private(set) var selection = Selection()
    public internal(set) var note: String?
    public internal(set) var busy: String?
    public var renaming: String?
    public var renameText = ""
    public var filter: DevicesFilter = .all {
        didSet { selection.retain(shownRows.map(\.key)) }
    }
    public var enabledTools: Set<DeviceTool> = []
    public var apkSizeReady = false
    public var addOpen = false
    public var address = ""
    public var code = ""
    public internal(set) var qr: QrSession?
    public internal(set) var qrOpen = false
    public internal(set) var qrStarting = false
    public internal(set) var qrError: String?
    public internal(set) var discovering = false
    public internal(set) var pairedHint = false
    public internal(set) var rowBusy: Set<String> = []
    public internal(set) var install: InstallFlow?
    @ObservationIgnored var installToken = 0
    @ObservationIgnored public var onTool: ((DeviceTool, DeviceRow) -> Void)?
    @ObservationIgnored public var paste: DeviceAgentPaste?
    @ObservationIgnored public var onConnectPhone: (() -> Void)?
    @ObservationIgnored var qrGen = 0
    @ObservationIgnored let hub: ChannelHub
    @ObservationIgnored private var listener: UUID?
    @ObservationIgnored var holdTail: Task<Void, Never>?
    @ObservationIgnored var probeTask: Task<Void, Never>?
    @ObservationIgnored var probedFor: Bool?

    public init(hub: ChannelHub) {
        self.hub = hub
    }

    public func listen() {
        guard listener == nil else { return }
        listener = hub.listen { [weak self] ev in self?.handle(ev) }
        setHold(true)
    }

    func setHold(_ on: Bool) {
        let hub = hub
        let prev = holdTail
        holdTail = Task {
            await prev?.value
            _ = await hub.call("ccm:dev-hold", [.bool(on)])
        }
    }

    public func unlisten() {
        probeTask?.cancel()
        probeTask = nil
        probedFor = nil
        guard let l = listener else { return }
        hub.unlisten(l)
        listener = nil
        setHold(false)
    }

    public var unavailable: ChannelError? {
        switch snap.error {
        case .offline?, .notPorted?: snap.error
        default: nil
        }
    }

    public var available: Bool { unavailable == nil }
    public var adbVersion: String? { snap.value?.adb }
    public var avdError: String? { avds.error.map { $0.detail.isEmpty ? $0.key : $0.detail } }
    public var pairInput: WifiPairInput { WifiPairInput.validate(address: address, code: code) }
    public var canPair: Bool { available && busy == nil && pairInput.isSubmittable }
    public var allSelected: Bool { selection.allSelected(total: shownRows.count) }
    public var selectedCount: Int { selection.keys.count }
    public func isSelected(_ key: String) -> Bool { selection.contains(key) }

    public func reload() async {
        listen()
        if snap.value == nil { snap = .loading }
        async let s = hub.call("ccm:dev-snapshot", [])
        async let a = hub.call("ccm:avd-list", [])
        let (sr, ar) = await (s, a)
        snap = Load.from(sr, DevicesDTO.snapshot)
        switch ar {
        case .success(let v):
            switch DevicesDTO.avds(v) {
            case .success(let list): avds = .ready(list)
            case .failure(let e): avds = .failed(e)
            }
        case .failure(let e):
            avds = .failed(e)
        }
        rebuild()
        await probeIfNeeded()
    }

    func rebuild() {
        rows = DeviceMerge.merge(MergeInput(adb: snap.value?.devices ?? [], avds: avds.value ?? [])).rows
        selection.retain(shownRows.map(\.key))
    }

    public func toggle(_ key: String) {
        selection.toggle(key)
    }

    public func toggleAll() {
        if allSelected { selection.clear() } else { selection.selectAll(shownRows.map(\.key)) }
    }

    public func startAvd(_ name: String, mode: AvdMode) async {
        await perform("ccm:avd-start", DevicesDTO.avdStartArgs(name, mode), label: name)
    }

    public func stopAvd(_ name: String) async {
        await perform("ccm:avd-stop", DevicesDTO.avdStopArgs(name), label: name)
    }

    public func wipeAvd(_ name: String) async {
        await startAvd(name, mode: .wipe)
    }

    public func pair() async {
        switch pairInput {
        case .connect(let a):
            pairedHint = false
            await perform("ccm:dev-connect", DevicesDTO.connectArgs(a), label: a)
            if note == L.s("devices.ok") { address = "" }
        case .pair(let a, let c): await pairWithCode(a, c)
        case .invalidCode: note = L.s("devices.badCode")
        case .invalidAddress: note = L.s("devices.badAddress")
        case .empty: break
        }
    }

    func perform(_ channel: String, _ args: [JSONValue], label: String) async {
        guard available, busy == nil else { return }
        busy = label
        note = nil
        let r = await hub.call(channel, args)
        busy = nil
        switch r {
        case .success(let v):
            let d = DevicesDTO.result(v)
            note = d.ok ? L.s("devices.ok") : DevErrorText.message(code: d.error, detail: d.detail)
        case .failure(let e):
            note = e.detail.isEmpty ? L.s(e.key) : e.detail
        }
        await reload()
    }

    func handle(_ ev: ChannelEvent) {
        guard ev.name == "ccm:dev-event" else { return }
        if let q = DevicesDTO.qrEvent(ev.payload) {
            applyQr(q)
            return
        }
        guard let list = DevicesDTO.event(ev.payload), var s = snap.value else { return }
        s.devices = list
        snap = .ready(s)
        rebuild()
    }
}
