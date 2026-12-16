import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class OrbitModel {
    public static let layoutKey = "ccm.mac.orbit.layout.v1"
    public static let groupingKey = "ccm.mac.orbit.grouping.v1"

    public var filter = OrbitFilter() { didSet { if filter != oldValue { rearrange(freeze: false) } } }
    public var layout: OrbitLayout { didSet { defaults.set(layout.rawValue, forKey: Self.layoutKey) } }
    public var grouping: OrbitGrouping {
        didSet {
            defaults.set(grouping.rawValue, forKey: Self.groupingKey)
            rearrange(freeze: false)
        }
    }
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
        rename.begin(ref, current: session(ref)?.displayName ?? "")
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
        let next = SessionDetailBuilder.build(t, state: input.state, machine: input.info, now: now)
        if next != detail { detail = next }
    }

    private func rearrange(freeze: Bool) {
        let frozen = freeze && !order.isEmpty
        let shown = OrbitArrange.sorted(cards.filter(filter.matches), previous: frozen ? order : nil)
        shownCount = shown.count
        let next = OrbitArrange.sections(shown, grouping: grouping, keepOrder: frozen)
        order = Dictionary(next.flatMap(\.cards).enumerated().map { ($0.element.id, $0.offset) }, uniquingKeysWith: { a, _ in a })
        if next != sections { sections = next }
        let nextBoard = BoardBuilder.columns(shown, expanded: expanded)
        if nextBoard != board { board = nextBoard }
    }
}
