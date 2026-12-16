import Foundation
@preconcurrency import OrreryFFI

public enum DiffHighlightMode: String, Sendable, CaseIterable, Equatable {
    case lines, words, split, chars, none
}

public enum DiffLayoutMode: String, Sendable, CaseIterable, Equatable {
    case inline, split
}

public struct DiffOptions: Sendable, Equatable {
    public var highlight: DiffHighlightMode
    public var collapse: Bool
    public var context: Int
    public var align: Bool

    public init(highlight: DiffHighlightMode = .words, collapse: Bool = true, context: Int = 3, align: Bool = false) {
        self.highlight = highlight
        self.collapse = collapse
        self.context = context
        self.align = align
    }
}

public enum DiffItemKind: Sendable, Equatable {
    case gap, fold, context, added, removed, note
}

public enum DiffBlockKind: Sendable, Equatable {
    case added, deleted, modified
}

public struct DiffItem: Sendable, Equatable, Identifiable {
    public var kind: DiffItemKind
    public var hunk: Int
    public var line: Int
    public var count: Int
    public var old: Int?
    public var new: Int?
    public var text: String
    public var block: Int?
    public var firstInBlock: Bool
    public var marks: [Range<Int>]

    public var id: String {
        switch kind {
        case .gap: "g\(hunk)"
        case .fold: "f\(hunk):\(line)"
        default: "r\(hunk):\(line)"
        }
    }

    public var foldKey: String { "\(hunk):\(line)" }
}

public struct DiffBlock: Sendable, Equatable {
    public var hunk: Int
    public var from: Int
    public var to: Int
    public var line1: Int
    public var line2: Int
    public var kind: DiffBlockKind
    public var dels: Int
    public var adds: Int
}

public struct DiffInline: Sendable, Equatable {
    public var items: [DiffItem]
    public var blocks: [DiffBlock]
    public var added: Int
    public var removed: Int
    public var hunks: Int
    public var binary: Bool

    public static let empty = DiffInline(items: [], blocks: [], added: 0, removed: 0, hunks: 0, binary: false)

    public func firstItem(ofBlock index: Int) -> DiffItem? {
        items.first { $0.block == index && $0.firstInBlock }
    }

    public func newLine(ofBlock index: Int) -> Int? {
        blocks.indices.contains(index) ? max(1, blocks[index].line1 + 1) : nil
    }
}

public enum SplitRowKind: Sendable, Equatable {
    case context, added, removed, note, fold, gap, pad
}

public struct SplitRow: Sendable, Equatable {
    public var kind: SplitRowKind
    public var text: String
    public var old: Int?
    public var new: Int?
    public var block: Int?
    public var key: String
    public var count: Int
    public var marks: [Range<Int>]
}

public struct SplitFrag: Sendable, Equatable {
    public var block: Int
    public var kind: DiffBlockKind
    public var l1Start: Int
    public var l1End: Int
    public var l2Start: Int
    public var l2End: Int
}

public struct DiffSplit: Sendable, Equatable {
    public var left: [SplitRow]
    public var right: [SplitRow]
    public var frags: [SplitFrag]
    public var blocks: [DiffBlock]
    public var added: Int
    public var removed: Int
    public var binary: Bool

    public static let empty = DiffSplit(left: [], right: [], frags: [], blocks: [], added: 0, removed: 0, binary: false)
}

public enum DiffCore {
    public static func inline(_ text: String, options: DiffOptions = DiffOptions(), expanded: Set<String> = []) -> DiffInline {
        let dto = OrreryFFI.gitDiffInline(
            text: text, highlight: options.highlight.rawValue, collapse: options.collapse,
            context: UInt32(clamping: options.context), expanded: expanded.sorted()
        )
        return DiffInline(
            items: dto.items.map(item), blocks: dto.blocks.map(block), added: Int(dto.added), removed: Int(dto.removed),
            hunks: Int(dto.hunks), binary: dto.binary
        )
    }

    public static func split(_ text: String, options: DiffOptions = DiffOptions(), expanded: Set<String> = []) -> DiffSplit {
        let dto = OrreryFFI.gitDiffSplit(
            text: text, highlight: options.highlight.rawValue, collapse: options.collapse,
            context: UInt32(clamping: options.context), expanded: expanded.sorted(), align: options.align
        )
        return DiffSplit(
            left: dto.left.map(splitRow), right: dto.right.map(splitRow), frags: dto.frags.map(frag), blocks: dto.blocks.map(block),
            added: Int(dto.added), removed: Int(dto.removed), binary: dto.binary
        )
    }

    public static func blockPatch(_ text: String, highlight: DiffHighlightMode, block: Int, context: Int = 3) -> String? {
        OrreryFFI.gitDiffBlockPatch(text: text, highlight: highlight.rawValue, block: UInt32(clamping: block), context: UInt32(clamping: context))
    }

    public static func mapRow(_ row: Double, frags: [SplitFrag], fromLeft: Bool) -> Double {
        OrreryFFI.gitDiffMapRow(row: row, frags: frags.map(fragDto), fromLeft: fromLeft)
    }

    public static func connectorPath(_ f: SplitFrag, lineHeight: Double, top1: Double, top2: Double, width: Double) -> String {
        OrreryFFI.gitDiffConnectorPath(frag: fragDto(f), lineHeight: lineHeight, top1: top1, top2: top2, width: width)
    }

    public static func visibleFrags(_ frags: [SplitFrag], lineHeight: Double, top1: Double, top2: Double, height: Double) -> [SplitFrag] {
        OrreryFFI.gitDiffVisibleFrags(frags: frags.map(fragDto), lineHeight: lineHeight, top1: top1, top2: top2, height: height).map(frag)
    }

    public static func midRow(scrollTop: Double, clientHeight: Double, lineHeight: Double) -> Double {
        OrreryFFI.gitDiffMidRow(scrollTop: scrollTop, clientHeight: clientHeight, lineHeight: lineHeight)
    }

    public static func scrollTop(forRow row: Double, lineHeight: Double, clientHeight: Double) -> Double {
        OrreryFFI.gitDiffScrollTopFor(row: row, lineHeight: lineHeight, clientHeight: clientHeight)
    }

    static func characterRanges(_ marks: [DiffMarkDto], in text: String) -> [Range<Int>] {
        guard !marks.isEmpty else { return [] }
        if text.utf8.count == text.count {
            return marks.compactMap { m in m.start < m.end ? Int(m.start)..<Int(m.end) : nil }
        }
        var offsets: [Int] = []
        var units = 0
        for (i, ch) in text.enumerated() {
            offsets.append(units)
            units += ch.utf16.count
            if i == text.count - 1 { offsets.append(units) }
        }
        func character(_ unit: Int) -> Int {
            var lo = 0, hi = offsets.count - 1
            while lo < hi {
                let mid = (lo + hi) / 2
                if offsets[mid] < unit { lo = mid + 1 } else { hi = mid }
            }
            return lo
        }
        return marks.compactMap { m in
            let a = character(Int(m.start)), b = character(Int(m.end))
            return a < b ? a..<b : nil
        }
    }

    static func positive(_ n: Int64) -> Int? { n >= 0 ? Int(n) : nil }

    static func item(_ d: DiffItemDto) -> DiffItem {
        let kind: DiffItemKind = switch d.kind {
        case .gap: .gap
        case .fold: .fold
        case .ctx: .context
        case .add: .added
        case .del: .removed
        case .note: .note
        }
        return DiffItem(
            kind: kind, hunk: Int(d.hunk), line: Int(d.line), count: Int(d.count), old: positive(d.old), new: positive(d.new),
            text: d.text, block: d.block >= 0 ? Int(d.block) : nil, firstInBlock: d.firstInBlock, marks: characterRanges(d.marks, in: d.text)
        )
    }

    static func blockKind(_ k: DiffBlockKindDto) -> DiffBlockKind {
        switch k {
        case .added: .added
        case .deleted: .deleted
        case .modified: .modified
        }
    }

    static func block(_ d: DiffBlockDto) -> DiffBlock {
        DiffBlock(hunk: Int(d.hunk), from: Int(d.from), to: Int(d.to), line1: Int(d.line1), line2: Int(d.line2), kind: blockKind(d.kind), dels: Int(d.dels), adds: Int(d.adds))
    }

    static func splitRow(_ d: SplitRowDto) -> SplitRow {
        let kind: SplitRowKind = switch d.kind {
        case .ctx: .context
        case .add: .added
        case .del: .removed
        case .note: .note
        case .fold: .fold
        case .gap: .gap
        case .pad: .pad
        }
        return SplitRow(
            kind: kind, text: d.text, old: positive(d.old), new: positive(d.new), block: d.block >= 0 ? Int(d.block) : nil,
            key: d.key, count: Int(d.count), marks: characterRanges(d.marks, in: d.text)
        )
    }

    static func frag(_ d: SplitFragDto) -> SplitFrag {
        SplitFrag(block: Int(d.block), kind: blockKind(d.kind), l1Start: Int(d.l1Start), l1End: Int(d.l1End), l2Start: Int(d.l2Start), l2End: Int(d.l2End))
    }

    static func fragDto(_ f: SplitFrag) -> SplitFragDto {
        let kind: DiffBlockKindDto = switch f.kind {
        case .added: .added
        case .deleted: .deleted
        case .modified: .modified
        }
        return SplitFragDto(
            block: UInt32(f.block), kind: kind, l1Start: UInt32(f.l1Start), l1End: UInt32(f.l1End), l2Start: UInt32(f.l2Start), l2End: UInt32(f.l2End)
        )
    }
}
