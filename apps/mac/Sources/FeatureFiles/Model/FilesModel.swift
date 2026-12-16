import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum ViewerState: Sendable, Equatable {
    case none, loading, text, binary(Int64), tooLarge(Int64), failed(LoadFailure)
}

@MainActor
@Observable
public final class FilesModel {
    public static let readLimit = 2 << 20

    public private(set) var tree: FileTreeState
    public private(set) var rows: [FileTreeRow] = []
    public private(set) var rootPhase: LoadPhase = .loading
    public private(set) var openPath: String?
    public private(set) var viewer: ViewerState = .none
    public private(set) var lines: [CodeLine] = []
    public private(set) var matches: [TextMatch] = []
    public private(set) var cursor = 0
    public private(set) var language: SyntaxLanguage?
    public private(set) var syntax: CodeSyntax?
    public var query = "" {
        didSet { if query != oldValue { search() } }
    }
    @ObservationIgnored private var raw: [String] = []
    @ObservationIgnored private var base: [CodeLine] = []
    @ObservationIgnored private let source: any FileSource
    @ObservationIgnored private var openToken = 0
    @ObservationIgnored private var searchToken = 0

    public init(root: String, source: any FileSource) {
        self.tree = FileTreeState(root: root)
        self.source = source
    }

    public var root: String { tree.root }
    public var current: TextMatch? { matches.indices.contains(cursor) ? matches[cursor] : nil }

    public func start() async {
        guard tree.children[tree.root] == nil else { return }
        do {
            tree.children[tree.root] = try await source.list(tree.root)
            rootPhase = (tree.children[tree.root] ?? []).isEmpty ? .empty : .ready
            rows = tree.rows()
        } catch {
            rootPhase = .failed(LoadFailure(error))
        }
    }

    public func activate(_ row: FileTreeRow) async {
        if row.entry.isDirectory { await toggle(row.entry.path) } else { await open(row.entry.path) }
    }

    public func toggle(_ path: String) async {
        if tree.expanded.contains(path) {
            tree.expanded.remove(path)
            rows = tree.rows()
            return
        }
        tree.expanded.insert(path)
        if tree.children[path] == nil {
            tree.loading.insert(path)
            rows = tree.rows()
            tree.children[path] = (try? await source.list(path)) ?? []
            tree.loading.remove(path)
        }
        rows = tree.rows()
    }

    public func open(_ path: String) async {
        openPath = path
        openToken += 1
        let mine = openToken
        viewer = .loading
        language = nil
        syntax = nil
        raw = []
        base = []
        lines = []
        matches = []
        do {
            let result = try await source.read(path, limit: Self.readLimit)
            guard mine == openToken else { return }
            switch result {
            case .text(let text):
                let lang = SyntaxLanguage.detect(path: path)
                let built = await Task.detached(priority: .userInitiated) { () -> ([String], [CodeLine], CodeSyntax?) in
                    let raw = TextSearch.lines(text)
                    let engine = CodeSyntax(lines: raw, path: path)
                    let states = engine == nil ? lang.map { SyntaxTokenizer.states(raw, $0) } : nil
                    return (raw, raw.enumerated().map { CodeLine(id: $0.offset, gutter: String($0.offset + 1), text: $0.element, state: states?[$0.offset] ?? 0) }, engine)
                }.value
                guard mine == openToken else { return }
                language = lang
                syntax = built.2
                raw = built.0
                base = built.1
                lines = built.1
                viewer = .text
                search()
            case .binary(let size): viewer = .binary(size)
            case .tooLarge(let size): viewer = .tooLarge(size)
            }
        } catch {
            if mine == openToken { viewer = .failed(LoadFailure(error)) }
        }
    }

    public func next() {
        guard !matches.isEmpty else { return }
        cursor = (cursor + 1) % matches.count
    }

    public func previous() {
        guard !matches.isEmpty else { return }
        cursor = (cursor - 1 + matches.count) % matches.count
    }

    public func handle(_ key: FieldKey) -> Bool {
        switch key {
        case .submit, .down: next()
        case .up: previous()
        case .cancel: query = ""
        default: return false
        }
        return true
    }

    private func search() {
        searchToken += 1
        let mine = searchToken
        let q = query
        let lines = raw
        Task {
            let found = await Task.detached(priority: .userInitiated) { TextSearch.find(q, in: lines) }.value
            guard mine == searchToken else { return }
            apply(found)
        }
    }

    private func apply(_ found: [TextMatch]) {
        var next = base
        for m in found where next.indices.contains(m.line) { next[m.line].marks.append(m.range) }
        matches = found
        cursor = 0
        lines = next
    }

    public var status: String? {
        guard !query.isEmpty else { return nil }
        if matches.isEmpty { return L.s("find.none") }
        let capped = matches.count >= TextSearch.maxMatches ? "+" : ""
        return L.f("find.count", cursor + 1, matches.count) + capped
    }
}
