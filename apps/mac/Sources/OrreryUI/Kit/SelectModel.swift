import Foundation

public struct SelectOption: Sendable, Equatable, Identifiable {
    public var value: String
    public var label: String
    public var disabled: Bool
    public var id: String { value }

    public init(_ value: String, _ label: String, disabled: Bool = false) {
        self.value = value
        self.label = label
        self.disabled = disabled
    }
}

public enum SelectModelConst {
    public static let typeaheadResetMs: UInt64 = 700
}

public struct SelectModel: Sendable, Equatable {
    public var options: [SelectOption]
    public var selected: Int?
    public var isOpen = false
    public var active: Int?
    public var filter = ""
    public var searchable: Bool
    private var typeahead = ""
    private var typeaheadAt: UInt64 = 0

    public init(options: [SelectOption], selected: Int?, searchable: Bool = false) {
        self.options = options
        self.selected = selected
        self.searchable = searchable
    }

    public var visible: [Int] {
        let f = filter.lowercased()
        return options.indices.filter { f.isEmpty || options[$0].label.lowercased().contains(f) }
    }

    public var noResults: Bool { isOpen && visible.isEmpty }

    private var enabled: [Int] { visible.filter { !options[$0].disabled } }

    public var selectedLabel: String? { selected.flatMap { options.indices.contains($0) ? options[$0].label : nil } }

    public mutating func open() {
        isOpen = true
        filter = ""
        let en = enabled
        active = selected.flatMap { en.contains($0) ? $0 : nil } ?? en.first
    }

    public mutating func close() {
        isOpen = false
        filter = ""
        typeahead = ""
    }

    @discardableResult
    public mutating func moveActive(_ step: Int) -> Bool {
        let en = enabled
        guard !en.isEmpty else { return false }
        let pos = active.flatMap { en.firstIndex(of: $0) } ?? -1
        let next = Self.wrap(pos, step, en.count)
        let changed = active != en[next]
        active = en[next]
        return changed
    }

    public mutating func edge(last: Bool) {
        active = last ? enabled.last : enabled.first
    }

    public mutating func typeChar(_ c: Character, nowMs: UInt64) {
        if searchable {
            filter.append(c)
            active = enabled.first
            return
        }
        if nowMs &- typeaheadAt > SelectModelConst.typeaheadResetMs { typeahead = "" }
        typeaheadAt = nowMs
        let fresh = typeahead.isEmpty
        typeahead.append(contentsOf: String(c).lowercased())
        let en = enabled
        guard !en.isEmpty else { return }
        let from = active.flatMap { en.firstIndex(of: $0) }.map { fresh ? $0 + 1 : $0 } ?? 0
        let hit = (0..<en.count).map { en[(from + $0) % en.count] }.first { options[$0].label.lowercased().hasPrefix(typeahead) }
        if let hit {
            active = hit
            if !isOpen { selected = hit }
        }
    }

    public mutating func backspace() {
        if !filter.isEmpty { filter.removeLast() }
        active = enabled.first
    }

    @discardableResult
    public mutating func commit() -> Int? {
        guard let a = active, options.indices.contains(a), !options[a].disabled, visible.contains(a) else { return nil }
        selected = a
        close()
        return a
    }

    public static func wrap(_ at: Int, _ step: Int, _ count: Int) -> Int {
        guard count > 0 else { return 0 }
        let n = at + step
        if at < 0 { return step >= 0 ? 0 : count - 1 }
        return ((n % count) + count) % count
    }
}
