import Foundation
import Observation
import OrreryBridge
import OrreryUI

@MainActor
@Observable
public final class ChangesModel {
    public let repo: String
    public private(set) var phase: LoadPhase = .loading
    public private(set) var files: [GitFileChange] = []
    public private(set) var selected: String?
    public private(set) var rows: [CodeLine] = []
    public private(set) var added = 0
    public private(set) var removed = 0
    public private(set) var diffLoading = false
    @ObservationIgnored private let git: any GitSource
    @ObservationIgnored private var token = 0

    public init(repo: String, git: any GitSource) {
        self.repo = repo
        self.git = git
    }

    public func load() async {
        if files.isEmpty { phase = .loading }
        do {
            let next = try await git.status(repo: repo)
            files = next
            phase = next.isEmpty ? .empty : .ready
            let keep = next.first { $0.path == selected } ?? next.first
            if let keep { await select(keep.path, force: true) } else { clearDiff() }
        } catch {
            files = []
            clearDiff()
            phase = .failed(LoadFailure(error))
        }
    }

    public func select(_ path: String, force: Bool = false) async {
        guard force || path != selected, let change = files.first(where: { $0.path == path }) else { return }
        selected = path
        token += 1
        let mine = token
        diffLoading = true
        let text = (try? await git.diff(repo: repo, change: change)) ?? ""
        let parsed = await Task.detached(priority: .userInitiated) { () -> ([CodeLine], Int, Int) in
            let rows = DiffParse.rows(text)
            let c = DiffParse.counts(rows)
            return (Self.lines(rows), c.added, c.removed)
        }.value
        guard mine == token else { return }
        rows = parsed.0
        added = parsed.1
        removed = parsed.2
        diffLoading = false
    }

    private func clearDiff() {
        selected = nil
        rows = []
        added = 0
        removed = 0
        diffLoading = false
    }

    nonisolated static func lines(_ rows: [DiffRow]) -> [CodeLine] {
        rows.map { r in
            CodeLine(id: r.id, gutter: r.oldLine.map(String.init) ?? "", gutter2: r.newLine.map(String.init) ?? "", text: r.text, tone: tone(r.kind))
        }
    }

    nonisolated static func tone(_ kind: DiffRowKind) -> CodeLineTone {
        switch kind {
        case .added: .added
        case .removed: .removed
        case .hunk: .hunk
        case .meta, .note: .meta
        case .context: .plain
        }
    }

    nonisolated public static func tone(_ kind: GitChangeKind) -> Tone {
        switch kind {
        case .added, .untracked: .status(.done)
        case .deleted, .conflicted: .status(.error)
        case .renamed, .typeChanged: .accent
        case .modified: .status(.waiting)
        }
    }
}
