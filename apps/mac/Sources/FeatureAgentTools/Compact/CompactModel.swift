import Foundation
import Observation
import OrreryBridge
import OrreryUI

@MainActor
@Observable
public final class CompactModel {
    public let handoff: HandoffModel
    public private(set) var busy = false
    public private(set) var failed = false
    public private(set) var filling = false
    @ObservationIgnored public var dismiss: () -> Void = {}
    @ObservationIgnored private let isBusy: @MainActor () async -> Bool
    @ObservationIgnored private let fill: @MainActor (String) async -> Bool
    @ObservationIgnored private var closed = false
    public let fileName: String

    public init(root: String, hub: ChannelHub, now: Date = Date(), isBusy: @escaping @MainActor () async -> Bool, fill: @escaping @MainActor (String) async -> Bool) {
        handoff = HandoffModel(root: root, hub: hub)
        fileName = Self.handoffName(now)
        self.isBusy = isBusy
        self.fill = fill
    }

    public static func handoffName(_ date: Date, zone: TimeZone = .current) -> String {
        let f = DateFormatter()
        f.locale = Locale(identifier: "en_US_POSIX")
        f.calendar = Calendar(identifier: .gregorian)
        f.timeZone = zone
        f.dateFormat = "yyyy-MM-dd-HHmm"
        return ".planning/HANDOFF-\(f.string(from: date)).md"
    }

    public func load() async {
        busy = await isBusy()
        await handoff.load()
    }

    public func fillHandoff() async {
        await insert(L.f("compact.prompt", fileName), idleOnly: true)
    }

    public func fillSlash() async {
        await insert("/compact", idleOnly: true)
    }

    public func fillResume(_ name: String) async {
        guard let line = HandoffResume.line(name) else { return }
        await insert(line, idleOnly: false)
    }

    public func close() {
        closed = true
        handoff.closing()
        dismiss()
    }

    private func insert(_ text: String, idleOnly: Bool) async {
        guard !filling, !closed else { return }
        filling = true
        defer { filling = false }
        failed = false
        if idleOnly {
            busy = await isBusy()
            if busy || closed { return }
        }
        let ok = await fill(text)
        guard !closed else { return }
        if ok { close() } else { failed = true }
    }
}
