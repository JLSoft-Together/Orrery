import Foundation
import Observation
import OrreryBridge

public struct OrbitNotice: Sendable, Equatable {
    public static let okSeconds = 1.8
    public static let errorSeconds = 4.0

    public var text: String
    public var error: Bool
}

@MainActor
@Observable
public final class OrbitModel {
    public static let layoutKey = "ccm.mac.orbit.layout.v1"
    public static let groupingKey = "ccm.mac.orbit.grouping.v1"

    public var filter = OrbitFilter() { didSet { if filter != oldValue { rearrange(freeze: false) } } }
    public var layout: OrbitLayout {
        didSet {
            defaults.set(layout.rawValue, forKey: Self.layoutKey)
            if layout != oldValue { rearrange(freeze: false) }
        }
    }
    public var projectFilterOn: Bool { projects.count > 1 && (layout == .board || grouping == .status) }
    public var grouping: OrbitGrouping {
        didSet {
            defaults.set(grouping.rawValue, forKey: Self.groupingKey)
            rearrange(freeze: false)
        }
    }
    public private(set) var projects: [String] = []
    public private(set) var notice: OrbitNotice?
    public var stuckMinutes = 10
    public private(set) var ignoredSensitive: Set<String> = []
    @ObservationIgnored private var noticeTask: Task<Void, Never>?
    public var holding = false { didSet { if !holding, oldValue { rearrange(freeze: false) } } }
    public private(set) var cards: [OrbitCard] = []
    public private(set) var sections: [OrbitSection] = []
    public private(set) var shownCount = 0
    public private(set) var counts = OrbitCounts()
    public private(set) var machines: [(id: String, name: String)] = []
    public private(set) var selected: SessionRef?
    public private(set) var detail: SessionDetail?
    public private(set) var board: [BoardColumn] = []
    public private(set) var expanded: Set<BoardColumnKind> = []
    public private(set) var commands: [CommandRow] = []
    public private(set) var compact = CompactGroups()
    public var commandsOpen: Bool { didSet { defaults.set(commandsOpen, forKey: Self.commandsKey) } }
    public var rename = AliasEdit()
    public var doneExpanded = false
    public static let commandsKey = "ccm.mac.orbit.commands.v1"
    @ObservationIgnored public var today: () -> Date = { Date() }
    @ObservationIgnored private var inputs: [OrbitMachineInput] = []
    @ObservationIgnored private var order: [String: Int] = [:]
    @ObservationIgnored private let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        layout = OrbitLayout(rawValue: defaults.string(forKey: Self.layoutKey) ?? "") ?? .grid
        grouping = OrbitGrouping(rawValue: defaults.string(forKey: Self.groupingKey) ?? "") ?? .status
        commandsOpen = defaults.bool(forKey: Self.commandsKey)
    }

    public func update(_ inputs: [OrbitMachineInput], pins: Set<String>, now: Date = Date()) {
        self.inputs = inputs
        let next = OrbitCardBuilder.cards(inputs, pins: pins, now: now)
        let nextMachines = inputs.map { (id: $0.info.id, name: $0.info.name) }
        if nextMachines.map(\.id) != machines.map(\.id) { machines = nextMachines }
        if let m = filter.machine, !nextMachines.contains(where: { $0.id == m }) { filter.machine = nil }
        if next != cards {
            cards = next
            counts = OrbitArrange.counts(next)
            let nextProjects = Array(Set(next.map(\.project))).sorted { $0.localizedStandardCompare($1) == .orderedAscending }
            if nextProjects != projects { projects = nextProjects }
            if let p = filter.project, !nextProjects.contains(p) { filter.project = nil }
            rearrange(freeze: holding)
        }
        let nextCompact = CompactGroups.build(OrbitArrange.sorted(next), now: now)
        if nextCompact != compact { compact = nextCompact }
        let nextCommands = CommandRows.build(inputs)
        if nextCommands != commands { commands = nextCommands }
        refreshDetail(now: now)
    }

    public func toggleStrip(_ kind: BoardColumnKind) {
        if expanded.contains(kind) { expanded.remove(kind) } else { expanded.insert(kind) }
        rearrange(freeze: false)
    }

    public func select(_ ref: SessionRef?) {
        selected = selected == ref ? nil : ref
        refreshDetail()
    }

    public var renaming: SessionRef? { rename.ref }

    public func beginRename(_ ref: SessionRef) {
        guard ref.isLocal else { return }
        rename.begin(ref, current: session(ref)?.displayName ?? "")
    }

    public func flash(_ text: String, error: Bool = false) {
        noticeTask?.cancel()
        notice = OrbitNotice(text: text, error: error)
        let seconds = error ? OrbitNotice.errorSeconds : OrbitNotice.okSeconds
        noticeTask = Task { [weak self] in
            try? await Task.sleep(for: .seconds(seconds))
            guard !Task.isCancelled else { return }
            self?.notice = nil
        }
    }

    public func ignoreSensitive(_ hit: SensitiveHit) {
        ignoredSensitive.insert(hit.ignoreKey)
        refreshDetail()
    }

    public func endRename() -> (SessionRef, String?)? {
        let ref = rename.ref
        return rename.finish(ref.flatMap(session))
    }

    public func cancelRename() {
        rename.cancel()
    }

    func session(_ ref: SessionRef) -> TerminalSession? {
        inputs.first { $0.info.id == ref.machine }?.state.terminals[ref.id]
    }

    func refreshDetail(now: Date = Date()) {
        guard let ref = selected, let input = inputs.first(where: { $0.info.id == ref.machine }), let t = input.state.terminals[ref.id] else {
            if detail != nil { detail = nil }
            if selected != nil, !inputs.isEmpty, session(selected!) == nil { selected = nil }
            return
        }
        let next = SessionDetailBuilder.build(t, state: input.state, machine: input.info, now: now, stuckMinutes: stuckMinutes, ignoredSensitive: ignoredSensitive)
        if next != detail { detail = next }
    }

    private func rearrange(freeze: Bool) {
        let frozen = freeze && !order.isEmpty
        var effective = filter
        if !projectFilterOn { effective.project = nil }
        let shown = OrbitArrange.sorted(cards.filter(effective.matches), previous: frozen ? order : nil)
        shownCount = shown.count
        let next = OrbitArrange.sections(shown, grouping: grouping, keepOrder: frozen)
        order = Dictionary(next.flatMap(\.cards).enumerated().map { ($0.element.id, $0.offset) }, uniquingKeysWith: { a, _ in a })
        if next != sections { sections = next }
        let nextBoard = BoardBuilder.columns(shown, expanded: expanded)
        if nextBoard != board { board = nextBoard }
    }
}
