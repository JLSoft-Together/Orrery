import SwiftUI
import OrreryBridge
import OrreryUI

struct GitLogSide: View {
    @Bindable var model: GitLogModel
    @AppStorage(GitLogMetrics.splitKey()) private var split = 0.55
    @State private var expanded: Set<String> = []

    var body: some View {
        GeometryReader { geo in
            let top = geo.size.height * GitLogMetrics.clampFraction(split)
            VStack(spacing: 0) {
                files.frame(height: top)
                LogRowDivider { split = GitLogMetrics.moved(split, by: $0, total: geo.size.height) }
                GitLogDetails(model: model).frame(maxHeight: .infinity)
            }
        }
        .accessibilityElement(children: .contain)
        .kitID("pane", "git.log.side")
    }

    private var files: some View {
        VStack(spacing: 0) {
            HStack {
                if model.detail != nil { SectionLabel(L.n("log.details.files", model.files.count)) }
                Spacer(minLength: 0)
            }
            .padding(.horizontal, Space.md)
            .frame(height: Size.tab)
            .hairline(.bottom)
            if model.snap.detailLoading && model.snap.detail == nil {
                KitText(L.s("log.details.loading"), .small, tone: .tertiary).padding(Space.lg).frame(maxWidth: .infinity, alignment: .leading)
                Spacer(minLength: 0)
            } else if model.detail != nil && model.files.isEmpty {
                KitText(L.s("log.details.noFiles"), .small, tone: .tertiary).padding(Space.lg).frame(maxWidth: .infinity, alignment: .leading)
                Spacer(minLength: 0)
            } else {
                KitOutline(
                    model.tree, name: "git.log.files", rowHeight: 22, expanded: $expanded,
                    selection: Binding(get: { model.selectedPath.map { "f:" + $0 } }, set: { id in
                        if let id, id.hasPrefix("f:") { model.pickFile(String(id.dropFirst(2))) }
                    }),
                    onActivate: { node in if let f = node.file { model.openFile(f, full: true) } },
                    menu: { node in node.file.map { model.fileMenu($0) } ?? [] }
                ) { node in GitLogFileCell(node: node) }
                .task(id: model.detail?.hash) { expanded = Set(LogFileTree.dirIDs(model.tree)) }
                if model.detail?.truncated == true {
                    KitText(L.f("log.details.truncated", model.files.count), .caption, tone: .tertiary).padding(Space.sm)
                }
            }
        }
    }

}

struct GitLogFileCell: View {
    let node: LogFileNode

    var body: some View {
        if let f = node.file {
            HStack(spacing: Space.sm) {
                Tag(f.letter, tone: Self.tone(f.kind), mono: true).accessibilityLabel(L.s("log.kind.\(f.kind)"))
                KitText(node.name, .small, truncation: .middle).help(f.origPath.map { "\($0) -> \(f.path)" } ?? f.path)
                Spacer(minLength: 0)
                if let a = f.added, let r = f.removed, a + r > 0 {
                    KitText("+\(a)", .monoSmall, tone: .status(.done))
                    KitText("-\(r)", .monoSmall, tone: .status(.error))
                }
            }
            .accessibilityElement(children: .combine)
            .kitID("row", "git.log.file." + f.path)
        } else {
            HStack(spacing: Space.sm) {
                KitIcon(.folder, size: .sm, tone: .secondary)
                KitText(node.name, .small)
                KitText("\(LogFileTree.fileCount(node))", .caption, tone: .tertiary)
                Spacer(minLength: 0)
            }
        }
    }

    static func tone(_ kind: String) -> Tone {
        switch kind {
        case "added": .status(.done)
        case "deleted": .status(.error)
        case "renamed", "copied": .accent
        default: .status(.waiting)
        }
    }
}

struct GitLogDetails: View {
    @Bindable var model: GitLogModel

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Space.md) {
                if let d = model.detail { loaded(d) } else if model.snap.detailLoading {
                    KitText(L.s("log.details.loading"), .small, tone: .tertiary)
                } else if let e = model.snap.detail?.error {
                    KitText(L.s("log.error.\(e)"), .small, tone: .secondary, lines: 3)
                } else {
                    KitText(L.s("log.details.select"), .small, tone: .tertiary, lines: 3)
                }
            }
            .padding(Space.lg)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .accessibilityElement(children: .contain)
        .kitID("pane", "git.log.details")
    }

    @ViewBuilder private func loaded(_ d: GitCommitDetail) -> some View {
        let hash = d.hash ?? ""
        KitText(d.message ?? "", .bodyStrong, lines: nil).textSelection(.enabled)
        if (d.parents?.count ?? 0) > 1 { KitText(L.s("log.details.mergeNote"), .caption, tone: .tertiary, lines: 3) }
        HStack(spacing: Space.sm) {
            KitButton(String(hash.prefix(8)), icon: .copy, variant: .ghost, id: "git.log.copyHash") { model.copy(hash) }
                .help(L.f("log.details.copyHash", hash))
            KitText(d.author ?? "", .small)
            if let email = d.email, !email.isEmpty {
                KitText("<\(email)>", .small, tone: .tertiary, truncation: .middle)
                IconButton(.copy, label: L.s("log.details.copyEmail"), size: .xs, id: "git.log.copyEmail") { model.copy(email, label: email) }
            }
        }
        if let t = d.authorTime { KitText(L.f("log.details.on", GitLogCell.short(t)), .small, tone: .secondary) }
        if let c = d.committer, let ct = d.commitTime, c != d.author || ct != d.authorTime {
            KitText(L.f("log.details.committedBy", c, GitLogCell.short(ct)), .caption, tone: .tertiary, lines: 2)
        }
        branches
    }

    @ViewBuilder private var branches: some View {
        switch model.branches {
        case .idle:
            KitButton(L.s("log.details.showBranches"), variant: .ghost, id: "git.log.contains") { model.findBranches() }
        case .loading:
            KitText(L.s("log.details.branchesLoading"), .small, tone: .tertiary)
        case .failed:
            KitText(L.s("log.details.notInBranch"), .small, tone: .tertiary)
        case .found(let list):
            if list.isEmpty {
                KitText(L.s("log.details.notInBranch"), .small, tone: .tertiary)
            } else {
                KitText(L.f("log.details.inBranches", list.count) + ": " + list.joined(separator: ", "), .small, tone: .secondary, lines: 6)
            }
        }
    }
}
