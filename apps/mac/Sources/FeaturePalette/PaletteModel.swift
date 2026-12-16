import Foundation
import Observation
import OrreryUI

public enum PaletteRowKind: Equatable {
    case item(String)
    case more(PaletteKind, Int)
    case file(String)
}

public struct PaletteRowEntry: Identifiable {
    public var pos: Int
    public var kind: PaletteRowKind
    public var item: PaletteItem?
    public var id: String {
        switch kind {
        case .item(let id): "i.\(id)"
        case .more(let k, _): "m.\(k.rawValue)"
        case .file(let p): "f.\(p)"
        }
    }
}

@MainActor
@Observable
public final class PaletteModel {
    public private(set) var items: [PaletteItem]
    public private(set) var rows: [PaletteRowEntry] = []
    public private(set) var files: [String] = []
    public private(set) var filesCut = false
    public private(set) var filesLoaded = false
    public private(set) var cursor = PaletteCursor()
    public private(set) var tab: PaletteKind = .all
    public var query = "" {
        didSet { if query != oldValue { refilter() } }
    }
    public var loadFiles: (@Sendable () async -> [String])?
    public var openFile: (String) -> Void = { _ in }
    public var dismiss: () -> Void = {}
    public var lock: PaletteKind? {
        didSet { refilter() }
    }
    @ObservationIgnored private var loading = false

    public init(items: [PaletteItem], files: [String]? = nil) {
        self.items = items
        if let files {
            self.files = files
            filesLoaded = true
        }
        refilter()
    }

    public var parsed: (kind: PaletteKind?, text: String) { lock == nil ? PaletteKind.split(query) : (nil, query.trimmingCharacters(in: .whitespaces)) }
    public var scope: PaletteKind { lock ?? parsed.kind ?? tab }
    public var kitName: String { lock == nil ? "palette" : "jump" }
    public var selected: Int { cursor.index }

    func section(_ i: Int) -> PaletteKind { PaletteKind.of(scope: items[i].scope) }

    func hays() -> [PaletteRank.Hay] {
        items.map { PaletteRank.Hay(label: $0.title, rest: $0.subtitle ?? "") }
    }

    func visible(in kind: PaletteKind, text: String) -> [Int] {
        let hits = PaletteRank.rank(text, hays()).filter { kind.admits(section($0)) }
        return hits.enumerated().sorted { a, b in
            let (ra, rb) = (bucket(a.element), bucket(b.element))
            return ra != rb ? ra < rb : a.offset < b.offset
        }.map(\.element)
    }

    func bucket(_ i: Int) -> Int { section(i) == .sessions ? items[i].rank : 0 }

    public func count(_ kind: PaletteKind) -> Int {
        let text = parsed.text
        if kind == .files { return PaletteRank.matchFiles(files, text, scoped: true).hits.count }
        return visible(in: kind, text: text).count
    }

    public func setTab(_ next: PaletteKind) {
        tab = next
        if parsed.kind != nil { query = parsed.text }
        refilter()
    }

    public func cycle(_ delta: Int) {
        let next = scope.cycle(delta)
        tab = next
        if parsed.kind != nil { query = parsed.text }
        refilter()
    }

    public func setFiles(_ list: [String], cut: Bool = false) {
        files = list
        filesCut = cut
        filesLoaded = true
        loading = false
        refilter()
    }

    func refilter() {
        let kind = scope
        let text = parsed.text
        let vis = visible(in: kind, text: text)
        let wantsFiles = kind == .files || (kind == .all && text.utf16.count >= PaletteRank.filesMinQuery)
        if wantsFiles { ensureFiles() }
        let hits = wantsFiles ? PaletteRank.matchFiles(files, text, scoped: kind == .files).hits : []
        var out: [PaletteRowEntry] = []
        func add(_ k: PaletteRowKind, _ item: PaletteItem? = nil) {
            out.append(PaletteRowEntry(pos: out.count, kind: k, item: item))
        }
        if kind == .all {
            for r in PaletteRank.cap(vis, section: { self.section($0) }) {
                switch r {
                case .item(let i): add(.item(items[i].id), items[i])
                case .more(let k, let n): add(.more(k, n))
                }
            }
            for h in hits.prefix(PaletteRank.groupCap) { add(.file(files[h])) }
        } else {
            for i in vis { add(.item(items[i].id), items[i]) }
            for h in hits { add(.file(files[h])) }
        }
        rows = out
        cursor.reset()
    }

    func ensureFiles() {
        guard !filesLoaded, !loading, let loadFiles else { return }
        loading = true
        Task { [weak self] in
            let list = await loadFiles()
            self?.setFiles(list)
        }
    }

    public func activate(_ pos: Int, alt: Bool = false) {
        guard rows.indices.contains(pos) else { return }
        let row = rows[pos]
        switch row.kind {
        case .more(let k, _): setTab(k)
        case .file(let path):
            dismiss()
            openFile(path)
        case .item:
            guard let item = row.item else { return }
            if alt, let a = item.alt {
                dismiss()
                a()
            } else {
                dismiss()
                item.run()
            }
        }
    }

    @discardableResult
    public func handle(_ key: FieldKey) -> Bool {
        switch key {
        case .cancel:
            dismiss()
            return true
        case .submit, .altSubmit:
            cursor.clamp(count: rows.count)
            activate(cursor.index, alt: key == .altSubmit)
            return true
        case .forget:
            cursor.clamp(count: rows.count)
            guard rows.indices.contains(cursor.index), let forget = rows[cursor.index].item?.forget else { return false }
            forget()
            return true
        case .tab, .backTab:
            if lock != nil { return true }
            cycle(key == .tab ? 1 : -1)
            return true
        default:
            return cursor.handle(key, count: rows.count)
        }
    }

    public func hover(_ pos: Int) {
        cursor = PaletteCursor(index: pos)
    }
}
