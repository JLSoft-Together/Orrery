import SwiftUI
import AppKit
import OrreryBridge
import OrreryUI

public struct HunkPopupInfo: Sendable, Equatable {
    public var index: Int
    public var total: Int
    public var kind: DiffBlockKind
    public var old: [SplitRow]
    public var added: Int
}

enum HunkPopupText {
    static func kindKey(_ kind: DiffBlockKind) -> String {
        switch kind {
        case .added: "diff.kind.added"
        case .deleted: "diff.kind.deleted"
        case .modified: "diff.kind.modified"
        }
    }

    static func copy(_ info: HunkPopupInfo) -> String { info.old.map(\.text).joined(separator: "\n") }

    static func step(_ index: Int, delta: Int, total: Int) -> Int {
        guard total > 0 else { return 0 }
        return ((index + delta) % total + total) % total
    }
}

struct HunkPopup: View {
    @Environment(ThemeStore.self) private var theme
    let info: HunkPopupInfo
    let rollbackBlocked: String?
    let canRollback: Bool
    let onStep: (Int) -> Void
    let onRollback: () -> Void
    let onClose: () -> Void

    var body: some View {
        let p = theme.palette
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: Space.sm) {
                Circle().fill(dot(p).color).frame(width: Size.dot, height: Size.dot)
                KitText(L.s(HunkPopupText.kindKey(info.kind)), .smallStrong)
                KitText(L.f("diff.change.position", info.index + 1, info.total), .small, tone: .tertiary)
                Spacer(minLength: Space.sm)
                IconButton(.chevronUp, label: L.s("diff.change.prev"), size: .sm, id: "hunk.prev") { onStep(-1) }.disabled(info.total < 2)
                IconButton(.chevronDown, label: L.s("diff.change.next"), size: .sm, id: "hunk.next") { onStep(1) }.disabled(info.total < 2)
                if canRollback {
                    KitButton(L.s("diff.popup.rollback"), icon: .discard, variant: .ghost, disabled: rollbackBlocked != nil, id: "hunk.rollback") { onRollback() }
                        .help(rollbackBlocked ?? L.s("diff.popup.rollback"))
                }
                if !info.old.isEmpty {
                    IconButton(.copy, label: L.s("diff.popup.copy"), size: .sm, id: "hunk.copy") { copy() }
                }
                IconButton(.close, label: L.s("diff.popup.close"), size: .sm, id: "hunk.close") { onClose() }
            }
            .padding(.horizontal, Space.md)
            .paneHeadHeight()
            .hairline(.bottom)
            if info.old.isEmpty {
                KitText(L.f("diff.popup.added", info.added), .small, tone: .secondary)
                    .padding(Space.md)
            } else {
                ScrollView {
                    VStack(alignment: .leading, spacing: 0) {
                        ForEach(Array(info.old.enumerated()), id: \.offset) { _, row in oldLine(row, p) }
                    }
                    .padding(.vertical, Space.xs)
                }
                .frame(maxHeight: Size.popupScroll)
                .accessibilityLabel(L.s("diff.popup.before"))
            }
        }
        .frame(width: Size.detailPanel)
        .kitID("hunk", "popup")
        .onKeyPress(.escape) { onClose(); return .handled }
    }

    private func oldLine(_ row: SplitRow, _ p: Palette) -> some View {
        var s = AttributedString(row.text.isEmpty ? " " : row.text)
        let count = s.characters.count
        for m in row.marks where m.lowerBound < count {
            let lo = s.index(s.startIndex, offsetByCharacters: m.lowerBound)
            let hi = s.index(s.startIndex, offsetByCharacters: min(m.upperBound, count))
            s[lo..<hi].backgroundColor = p.error.with(alpha: 0.34).color
        }
        return Text(s)
            .kitFont(.mono)
            .foregroundStyle(p.ink.color)
            .lineLimit(1)
            .padding(.horizontal, Space.md)
            .frame(maxWidth: .infinity, minHeight: Dim.CodeView.row, alignment: .leading)
            .background(p.error.with(alpha: 0.10).color)
    }

    private func dot(_ p: Palette) -> RGBA {
        switch info.kind {
        case .added: p.done
        case .deleted: p.error
        case .modified: p.accent
        }
    }

    private func copy() {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(HunkPopupText.copy(info), forType: .string)
    }
}
