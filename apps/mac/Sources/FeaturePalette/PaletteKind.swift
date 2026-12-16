import Foundation

public enum PaletteKind: String, CaseIterable, Sendable {
    case all, sessions, files, commands, projects, prompts

    public static let tabs: [PaletteKind] = [.all, .sessions, .files, .commands, .projects]

    public var titleKey: String {
        switch self {
        case .all: "palette.scope.all"
        case .sessions: "palette.scope.sessions"
        case .files: "palette.scope.files"
        case .commands: "palette.scope.commands"
        case .projects: "palette.scope.projects"
        case .prompts: "palette.scope.prompts"
        }
    }

    public var prefix: Character? {
        switch self {
        case .all: nil
        case .sessions: "@"
        case .files: "#"
        case .commands: ">"
        case .projects: ":"
        case .prompts: ";"
        }
    }

    public static func of(scope: String?) -> PaletteKind {
        scope.flatMap(PaletteKind.init(rawValue:)) ?? .commands
    }

    public func admits(_ section: PaletteKind) -> Bool {
        switch self {
        case .all: true
        case .files: false
        default: self == section
        }
    }

    public func cycle(_ delta: Int) -> PaletteKind {
        let tabs = Self.tabs
        let idx = tabs.firstIndex(of: self) ?? -1
        return tabs[((idx + delta) % tabs.count + tabs.count) % tabs.count]
    }

    public static func split(_ query: String) -> (kind: PaletteKind?, text: String) {
        let lead = query.drop(while: { $0.isWhitespace })
        if let first = lead.first, let hit = allCases.first(where: { $0.prefix == first }) {
            return (hit, String(lead.dropFirst()).trimmingCharacters(in: .whitespacesAndNewlines))
        }
        return (nil, query.trimmingCharacters(in: .whitespacesAndNewlines))
    }
}
