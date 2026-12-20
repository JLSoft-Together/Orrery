import Foundation
import Observation
import OrreryBridge
import OrreryUI

@MainActor
@Observable
public final class CommentsModel {
    public static let maxComments = 100

    public let repo: String
    public private(set) var items: [DiffComment] = []
    public private(set) var selection: ClosedRange<Int>?
    public private(set) var sending = false
    public var draft = ""
    public var note: GitNote?
    @ObservationIgnored private var anchor: Int?
    @ObservationIgnored private let defaults: UserDefaults

    public init(repo: String, defaults: UserDefaults = .standard) {
        self.repo = repo
        self.defaults = defaults
        if let data = defaults.data(forKey: Prefs.diffComments(repo)), let saved = try? JSONDecoder().decode([DiffComment].self, from: data) {
            items = saved
        }
    }

    public func select(_ id: Int, extend: Bool) {
        if extend, let a = anchor {
            selection = min(a, id)...max(a, id)
        } else if selection == id...id {
            clearSelection()
        } else {
            anchor = id
            selection = id...id
        }
    }

    public func clearSelection() {
        selection = nil
        anchor = nil
        draft = ""
    }

    @discardableResult
    public func save(path: String, rows: [CodeLine]) -> Bool {
        let text = draft.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let sel = selection, !text.isEmpty, items.count < Self.maxComments else { return false }
        let picked = rows.filter { sel.contains($0.id) && $0.tone != .meta && $0.tone != .hunk }
        guard !picked.isEmpty else { return false }
        let numbers = picked.compactMap { Int($0.gutter2 ?? "") ?? Int($0.gutter) }
        let onlyRemoved = picked.allSatisfy { $0.tone == .removed }
        let comment = DiffComment(
            path: path, startLine: numbers.min(), endLine: numbers.max(),
            snippet: DiffCommentPrompt.snippet(picked.map(\.text)), text: text, removed: onlyRemoved ? true : nil
        )
        items.append(comment)
        persist()
        clearSelection()
        return true
    }

    public func remove(_ id: String) {
        items.removeAll { $0.id == id }
        persist()
    }

    public func clearAll() {
        items = []
        note = nil
        persist()
    }

    public func comments(for path: String) -> [DiffComment] {
        items.filter { $0.path == path }
    }

    public func reconcile(path: String, rows: [CodeLine]) {
        let texts = rows.filter { $0.tone != .meta && $0.tone != .hunk }.map(\.text)
        var changed = false
        for i in items.indices where items[i].path == path {
            let stale = DiffCommentPrompt.reconcile(items[i], texts: texts)
            if stale != items[i].stale {
                items[i].stale = stale
                changed = true
            }
        }
        if changed { persist() }
    }

    public var prompt: String { DiffNotesPrompt.build(items, repo: repo).text }

    public func send(to target: CommentTarget, input: any PaneInput) async {
        guard !items.isEmpty, !sending else { return }
        let built = DiffNotesPrompt.build(items, repo: repo)
        guard !built.text.isEmpty, built.included > 0 else {
            note = GitNote(text: L.s("comments.empty"), error: true)
            return
        }
        sending = true
        let result = await input.insert(built.text, into: target.target)
        sending = false
        switch result {
        case .pasted: note = GitNote(text: L.f("comments.sent", built.included, target.title), error: false)
        case .logged: note = GitNote(text: L.f("comments.logged", built.included), error: false)
        case .unavailable: note = GitNote(text: L.s("comments.unavailable"), error: true)
        }
    }

    private func persist() {
        let key = Prefs.diffComments(repo)
        if items.isEmpty {
            defaults.removeObject(forKey: key)
        } else if let data = try? JSONEncoder().encode(items) {
            defaults.set(data, forKey: key)
        }
    }
}
