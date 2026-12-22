import AppKit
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

    public internal(set) var tree: FileTreeState
    public internal(set) var rows: [FileTreeRow] = []
    public internal(set) var rootPhase: LoadPhase = .loading
    public internal(set) var openPath: String?
    public private(set) var viewer: ViewerState = .none
    public internal(set) var focusLine: Int?
    public private(set) var lines: [CodeLine] = []
    public private(set) var matches: [TextMatch] = []
    public private(set) var cursor = 0
    public private(set) var language: SyntaxLanguage?
    public private(set) var textRevision = 0
    public private(set) var syntax: CodeSyntax?
    public internal(set) var edit: FileEdit?
    public internal(set) var editBlock: String?
    public internal(set) var startingEdit = false
    public internal(set) var offer: DraftOffer?
    public internal(set) var entry = EntryState()
    public internal(set) var access = AccessPhase.idle
    public var query = "" {
        didSet {
            guard query != oldValue else { return }
            if let edit { edit.find(query) } else { search() }
        }
    }
    @ObservationIgnored private var raw: [String] = []
    @ObservationIgnored private var base: [CodeLine] = []
    @ObservationIgnored let source: any FileSource
    @ObservationIgnored private var openToken = 0
    @ObservationIgnored private var searchToken = 0
    @ObservationIgnored let desk: EditorDesk?
    @ObservationIgnored let watch: FolderWatch?
    @ObservationIgnored var editToken = 0
    @ObservationIgnored var closed = false
    @ObservationIgnored var offerToken = 0
    @ObservationIgnored var entryToken = 0
    public internal(set) var history: HistoryState?
    public internal(set) var navTab = NavTab.tree
    public internal(set) var outline: [OutlineItem]?
    public internal(set) var gotoNote: String?
    public internal(set) var externalNote: String?
    @ObservationIgnored var selectedText: @MainActor () -> String? = { SelectedText.of(NSApp.keyWindow?.firstResponder) }
    public var preview = false
    public let finder: FinderModel
    @ObservationIgnored var flutter: FlutterPreviewModel?
    @ObservationIgnored var outlineToken = 0
    @ObservationIgnored var outlinePath: String?
    @ObservationIgnored var jumpToken = 0
    public internal(set) var blame: BlameState?
    @ObservationIgnored var blameToken = 0
    @ObservationIgnored var historyToken = 0
    @ObservationIgnored var lastFolder: String?
    @ObservationIgnored var retryApply: Duration = .milliseconds(200)
    @ObservationIgnored var compareDeadline: Duration = .seconds(10)

    public init(root: String, source: any FileSource, desk: EditorDesk? = nil) {
        self.tree = FileTreeState(root: root)
        self.source = source
        self.desk = desk
        self.watch = desk.map { FolderWatch(hub: $0.hub) }
        self.finder = FinderModel(root: root, channels: desk.map { HubChannels($0.hub) }, limit: Self.readLimit)
        desk?.register(self)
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
        lastFolder = row.entry.isDirectory ? row.entry.path : EntryRules.parent(row.entry.path)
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
        if let edit {
            if edit.path == path { return }
            if edit.isDirty {
                edit.guardLeave(.open(path))
                return
            }
            edit.detach()
            dropEdit()
        }
        await load(path)
    }

    func load(_ path: String) async {
        editToken += 1
        startingEdit = false
        editBlock = nil
        openPath = path
        viewer = .loading
        focusLine = nil
        language = nil
        syntax = nil
        raw = []
        base = []
        lines = []
        matches = []
        watchOpenFile()
        gotoNote = nil
        externalNote = nil
        access = .idle
        lookForDraft()
        await read(path, quiet: false)
    }

    func refresh() async {
        guard let path = openPath, edit == nil, viewer != .loading else { return }
        await read(path, quiet: true)
    }

    private func read(_ path: String, quiet: Bool) async {
        openToken += 1
        let mine = openToken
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
                textRevision += 1
                search(keeping: quiet ? cursor : 0)
                followBlame()
            case .binary(let size): viewer = .binary(size)
            case .tooLarge(let size): viewer = .tooLarge(size)
            }
        } catch {
            if mine == openToken, !quiet { viewer = .failed(LoadFailure(error)) }
        }
    }

    func closeDocument() {
        openToken += 1
        editToken += 1
        blameToken += 1
        blame = nil
        forgetOffer()
        openPath = nil
        viewer = .none
        language = nil
        syntax = nil
        raw = []
        base = []
        lines = []
        matches = []
        watchOpenFile()
    }

    public func next() {
        if let edit {
            edit.step(1)
            return
        }
        guard !matches.isEmpty else { return }
        cursor = (cursor + 1) % matches.count
    }

    public func previous() {
        if let edit {
            edit.step(-1)
            return
        }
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

    private func search(keeping at: Int = 0) {
        searchToken += 1
        let mine = searchToken
        let q = query
        let lines = raw
        Task {
            let found = await Task.detached(priority: .userInitiated) { TextSearch.find(q, in: lines) }.value
            guard mine == searchToken else { return }
            apply(found, at: at)
        }
    }

    private func apply(_ found: [TextMatch], at: Int) {
        var next = base
        for m in found where next.indices.contains(m.line) { next[m.line].marks.append(m.range) }
        matches = found
        cursor = found.indices.contains(at) ? at : 0
        lines = next
    }

    public var status: String? {
        guard !query.isEmpty else { return nil }
        let count = edit?.hits.count ?? matches.count
        if count == 0 { return L.s("find.none") }
        let capped = count >= TextSearch.maxMatches ? "+" : ""
        return L.f("find.count", (edit?.hitCursor ?? cursor) + 1, count) + capped
    }
}
