import SwiftUI
import OrreryBridge
import OrreryUI

enum DraftText {
    static func stamp(_ ms: Double) -> String {
        let f = DateFormatter()
        f.locale = L.locale
        f.dateStyle = .medium
        f.timeStyle = .short
        return f.string(from: Date(timeIntervalSince1970: ms / 1000))
    }
}

struct DraftOfferBanner: View {
    let model: FilesModel
    let offer: DraftOffer

    var body: some View {
        let key = offer.failed ? "files.draft.failed" : offer.row.changed ? "files.draft.changed" : "files.draft.found"
        Banner(offer.failed ? .error : .waiting, title: L.f(key, DraftText.stamp(offer.row.time)), tone: .status(offer.failed ? .error : .waiting)) {
            KitButton(L.s("files.draft.restore"), icon: .history, variant: .primary, disabled: offer.busy, id: "files-draft-restore") {
                Task { await model.restoreOffer() }
            }
            KitButton(L.s(offer.compare == nil ? "files.draft.compare" : "files.draft.hide"), icon: .split, id: "files-draft-compare") { model.toggleCompare() }
            KitButton(L.s(offer.confirm ? "files.draft.discardConfirm" : "files.draft.discard"), variant: .danger, id: "files-draft-discard") { model.discardOffer() }
        }
        .wrappingTitle()
        .padding(.horizontal, Space.lg)
        .padding(.vertical, Space.xs)
    }
}

struct DraftCompareView: View {
    let compare: DraftCompare
    let wrap: Bool

    static func lines(_ diff: DraftDiff) -> [CodeLine] {
        diff.lines.enumerated().map { i, l in
            let tone: CodeLineTone = switch l.kind {
            case .added: .added
            case .removed: .removed
            case .hunk: .hunk
            case .context: .plain
            }
            return CodeLine(id: i, gutter: l.oldLine.map(String.init) ?? "", gutter2: l.newLine.map(String.init) ?? "", text: l.text, tone: tone)
        }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            KitText(L.s("files.draft.legend"), .small, tone: .tertiary)
                .padding(.horizontal, Space.lg)
            switch compare {
            case .loading:
                ShimmerRows(count: 8).padding(Space.xl)
            case .same:
                KitText(L.s("files.draft.same"), .small, tone: .secondary).padding(Space.lg)
            case .failed:
                Banner(.error, title: L.s("files.draft.compareFailed"), tone: .status(.error)) { EmptyView() }
                    .wrappingTitle()
                    .padding(.horizontal, Space.lg)
            case .ready(let diff):
                CodeView(Self.lines(diff), style: CodeLineStyle(wrap: wrap, twoGutters: true), minimap: false)
                    .kitSurface(.sunken)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    }
}

public struct DraftNotice: View {
    let center: DraftCenter

    public init(center: DraftCenter) {
        self.center = center
    }

    public var body: some View {
        if center.found > 0 {
            Banner(.history, title: L.f("files.draft.notice", center.found), tone: .status(.idle), close: { center.dismissNotice() }) {
                KitButton(L.s("files.draft.view"), id: "drafts-notice-view") { center.openList() }
            }
        }
    }
}

public struct DraftListDialog: View {
    let center: DraftCenter
    let open: (DraftRow) -> Void

    public init(center: DraftCenter, open: @escaping (DraftRow) -> Void) {
        self.center = center
        self.open = open
    }

    public var body: some View {
        DialogCard(.history, title: L.f("files.draft.title", center.rows.count), dismiss: { center.closeList() }, id: "drafts-dialog") {
            content.frame(minHeight: Dim.CodeView.row * 8, alignment: .top)
        } footer: {
            KitButton(L.s("files.draft.close"), id: "drafts-close") { center.closeList() }
        }
    }

    @ViewBuilder private var content: some View {
        switch center.phase {
        case .loading:
            ShimmerRows(count: 4)
        case .failed:
            VStack(alignment: .leading, spacing: Space.md) {
                Banner(.error, title: L.s("files.draft.failed.short"), tone: .status(.error)) { EmptyView() }
                KitButton(L.s("files.draft.retry"), icon: .refresh, id: "drafts-retry") { Task { await center.load() } }
            }
        case .ready:
            if center.rows.isEmpty {
                KitText(L.s("files.draft.none"), .small, tone: .tertiary)
            } else {
                KitList(center.rows, spacing: Space.md) { row in self.row(row) }
            }
        }
    }

    private func row(_ row: DraftRow) -> some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            KitText(row.name, .smallStrong, truncation: .middle)
            KitText(row.folder, .small, tone: .tertiary, truncation: .middle)
            HStack(spacing: Space.sm) {
                KitText(DraftText.stamp(row.time), .small, tone: .tertiary)
                if let copied = center.copied, copied.id == row.id {
                    KitIcon(copied.ok ? .done : .error, size: .sm, tone: .status(copied.ok ? .done : .error))
                    KitText(L.s(copied.ok ? "files.draft.copied" : "files.draft.failed.short"), .small)
                }
                Spacer(minLength: Space.md)
                KitButton(L.s("files.draft.open"), icon: .jump) {
                    center.closeList()
                    open(row)
                }
                KitButton(L.s("files.draft.copy"), icon: .copy, variant: .ghost) { Task { await center.copyText(row) } }
                KitButton(L.s(center.confirm == row.id ? "files.draft.discardConfirm" : "files.draft.discard"), variant: .danger) { center.discard(row) }
            }
        }
        .accessibilityElement(children: .contain)
    }
}
