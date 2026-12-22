import Foundation
@preconcurrency import OrreryFFI

public struct EntryMenuItem: Sendable, Equatable, Identifiable {
    public var id: String
    public var shortcut: String?
    public var disabled: Bool
}

public enum EntryKey: Sendable, Equatable {
    case rename, trash
}

public struct DraftDiffLine: Sendable, Equatable {
    public enum Kind: Sendable, Equatable { case hunk, context, added, removed }
    public var kind: Kind
    public var oldLine: Int?
    public var newLine: Int?
    public var text: String
}

public struct DraftDiff: Sendable, Equatable {
    public var identical: Bool
    public var lines: [DraftDiffLine]
}

public enum FileRules {
    public static func entryMenu(path: String, name: String, depth: Int, directory: Bool) -> [EntryMenuItem] {
        explorerEntryMenu(path: path, name: name, depth: UInt32(max(depth, 0)), directory: directory, mac: true)
            .map { EntryMenuItem(id: $0.id, shortcut: $0.shortcut, disabled: $0.disabled) }
    }

    public static func entryKey(_ key: String, shift: Bool, ctrl: Bool, meta: Bool, alt: Bool) -> EntryKey? {
        switch explorerEntryKey(key: key, shift: shift, ctrl: ctrl, meta: meta, alt: alt, mac: true) {
        case .rename: .rename
        case .trash: .trash
        case nil: nil
        }
    }

    public static func isSecret(_ path: String) -> Bool { editorSecretPath(path: path) }

    public static func yamlTree(_ text: String) -> String? { editorYamlTree(text: text) }

    public static func draftDiff(disk: String, draft: String) -> DraftDiff {
        let d = editorDraftDiff(disk: disk, draft: draft)
        return DraftDiff(identical: d.identical, lines: d.rows.map { r in
            let kind: DraftDiffLine.Kind = switch r.kind {
            case .hunk: .hunk
            case .context: .context
            case .added: .added
            case .removed: .removed
            }
            return DraftDiffLine(kind: kind, oldLine: r.oldLine.map { Int($0) }, newLine: r.newLine.map { Int($0) }, text: r.text)
        })
    }
}
