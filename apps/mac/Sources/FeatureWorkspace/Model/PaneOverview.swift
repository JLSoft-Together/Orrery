import Foundation
import OrreryBridge
import OrreryUI

enum TextFold {
    static func fold(_ s: String) -> String {
        s.replacingOccurrences(of: "đ", with: "d").replacingOccurrences(of: "Đ", with: "d")
            .folding(options: [.caseInsensitive, .diacriticInsensitive], locale: nil)
    }

    static func matches(_ query: String, in fields: [String?]) -> Bool {
        let words = fold(query).split(separator: " ").map(String.init)
        guard !words.isEmpty else { return true }
        let hay = fold(fields.compactMap { $0 }.joined(separator: " "))
        return words.allSatisfy { hay.contains($0) }
    }
}

public struct OverviewSource {
    public var title: (PaneTab) -> String
    public var status: (PaneTab) -> SessionStatus?
    public var subtitle: (PaneTab) -> String?
    public var tail: (String) -> [String]

    public init(
        title: @escaping (PaneTab) -> String = { $0.title },
        status: @escaping (PaneTab) -> SessionStatus? = { _ in nil },
        subtitle: @escaping (PaneTab) -> String? = { $0.cwd },
        tail: @escaping (String) -> [String] = { _ in [] }
    ) {
        self.title = title
        self.status = status
        self.subtitle = subtitle
        self.tail = tail
    }
}

public struct OverviewItem: Identifiable, Equatable {
    public var id: String
    public var title: String
    public var icon: Icon
    public var subtitle: String?
    public var status: SessionStatus?
    public var tail: [String]
    public var description: String?
    public var terminal: Bool
}

public struct PaneOverview: Equatable {
    public static let tailLines = 6

    public let items: [OverviewItem]
    public private(set) var query = ""
    public private(set) var index = 0

    public init(items: [OverviewItem], startAt: Int = 0) {
        self.items = items
        index = items.isEmpty ? 0 : min(max(startAt, 0), items.count - 1)
    }

    static func descriptionKey(_ source: PaneSource) -> String {
        switch source {
        case .changes: "ws.overview.changes"
        case .log: "ws.overview.log"
        default: "ws.overview.files"
        }
    }

    public static func items(tabs: [PaneTab], mru: [String], source: OverviewSource) -> [OverviewItem] {
        let byId = Dictionary(tabs.map { ($0.id, $0) }, uniquingKeysWith: { a, _ in a })
        var ordered = mru.compactMap { byId[$0] }
        let used = Set(ordered.map(\.id))
        ordered += tabs.filter { !used.contains($0.id) }
        return ordered.map { tab in
            let terminal = tab.source == .shell || tab.session != nil
            return OverviewItem(
                id: tab.id,
                title: source.title(tab),
                icon: tab.icon,
                subtitle: source.subtitle(tab),
                status: source.status(tab),
                tail: terminal ? Array(source.tail(tab.id).suffix(tailLines)) : [],
                description: terminal ? nil : L.s(PaneOverview.descriptionKey(tab.source)),
                terminal: terminal
            )
        }
    }

    public var visible: [OverviewItem] {
        items.filter { TextFold.matches(query, in: [$0.title, $0.subtitle]) }
    }

    public var selectedId: String? {
        let v = visible
        return v.indices.contains(index) ? v[index].id : nil
    }

    public var selectedIndex: Int { index }

    public mutating func setQuery(_ q: String) {
        guard q != query else { return }
        query = q
        index = 0
    }

    public mutating func next() {
        let n = visible.count
        if n > 0 { index = (index + 1) % n }
    }

    public mutating func previous() {
        let n = visible.count
        if n > 0 { index = (index - 1 + n) % n }
    }

    public mutating func move(dx: Int, dy: Int, columns: Int) {
        let n = visible.count
        guard n > 0 else { return }
        if dx > 0 { next() } else if dx < 0 { previous() }
        if dy != 0 { index = min(max(index + dy * max(columns, 1), 0), n - 1) }
    }
}
