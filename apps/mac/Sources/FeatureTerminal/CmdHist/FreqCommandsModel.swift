import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class FreqCommandsModel {
    public private(set) var chips: [FreqChip] = []
    public private(set) var hiddenCount = 0
    @ObservationIgnored let project: String?
    @ObservationIgnored let fetch: @Sendable (String) async -> Result<JSONValue, ChannelError>
    @ObservationIgnored let mask: @Sendable (String) -> String
    @ObservationIgnored let read: () -> String?
    @ObservationIgnored let write: (String) -> Void
    @ObservationIgnored private var history: [CmdHistEntry] = []
    @ObservationIgnored private var prefs = FreqPrefs()
    @ObservationIgnored private var ticket = 0

    public init(
        cwd: String?, mask: @escaping @Sendable (String) -> String = { $0 },
        read: @escaping () -> String? = { nil }, write: @escaping (String) -> Void = { _ in },
        fetch: @escaping @Sendable (String) async -> Result<JSONValue, ChannelError>
    ) {
        project = CmdHistRules.project(cwd)
        self.mask = mask
        self.read = read
        self.write = write
        self.fetch = fetch
    }

    public func load() async {
        guard let project else {
            chips = []
            hiddenCount = 0
            return
        }
        ticket += 1
        let mine = ticket
        prefs = FreqRules.parseStore(read(), mask: mask)[project] ?? FreqPrefs()
        let reply = await fetch(project)
        guard mine == ticket, !Task.isCancelled else { return }
        if case .success(let v) = reply { history = CmdHistRules.parse(v, mask: mask) }
        rebuild()
    }

    public func togglePin(_ cmd: String) { update(FreqRules.togglePin(prefs, cmd, mask: mask)) }
    public func hide(_ cmd: String) { update(FreqRules.hide(prefs, cmd, mask: mask)) }
    public func showHidden() { update(FreqRules.clearHidden(prefs)) }

    public var stripVisible: Bool { !chips.isEmpty || hiddenCount > 0 }

    private func update(_ next: FreqPrefs) {
        guard let project else { return }
        prefs = next
        let store = FreqRules.parseStore(read(), mask: mask)
        if let raw = FreqRules.encode(store, project: project, prefs: next, mask: mask) { write(raw) }
        rebuild()
    }

    private func rebuild() {
        chips = FreqRules.rank(history, prefs: prefs, mask: mask)
        hiddenCount = prefs.hidden.count
    }
}
