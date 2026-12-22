import SwiftUI
import OrreryBridge
import OrreryUI

public struct GitLogView: View {
    @Bindable var model: GitLogModel
    @AppStorage(GitLogMetrics.widthKey()) private var sideWidth = Double(GitLogMetrics.sideDefault)
    @AppStorage(GitLogMetrics.previewKey()) private var previewSplit = 0.45
    @AppStorage(GitLogMetrics.refsKey()) private var refsWidth = Double(GitLogMetrics.refsDefault)
    @State private var liveSide: CGFloat?
    @State private var liveRefs: CGFloat?

    public init(model: GitLogModel) {
        self.model = model
    }

    public var body: some View {
        VStack(spacing: 0) {
            toolbar
            if let n = model.remote?.note, model.remote?.tab == nil {
                InlineNote(n.text, tone: n.error ? .status(.error) : .secondary, icon: n.error ? .error : .done) { model.remote?.note = nil }
                    .hairline(.bottom)
            }
            if let n = model.push?.notice {
                InlineNote(n.text, tone: n.error ? .status(.error) : .secondary, icon: n.error ? .error : .done) { model.push?.notice = nil }
                    .hairline(.bottom)
            }
            content
        }
        .kitSurface(.surface)
        .background { LogKeyMonitor { event, scope in model.handleKey(event, in: scope) } }
        .overlay { GitLogRefsDialogs(refs: model.refsModel) }
        .overlay { GitRangeDialog(model: model.rangeModel) { hash in model.pickRange(hash) } }
        .overlay { if let push = model.push { GitPushDialog(model: push) } }
        .overlay { if let remote = model.remote { RemoteDialog(model: remote) } }
        .overlay { if let worktrees = model.worktrees { WorktreeDialog(model: worktrees) } }
        .task { model.start() }
        .onAppear { model.setVisible(true) }
        .onDisappear { model.setVisible(false) }
        .accessibilityElement(children: .contain)
        .kitID("pane", "git.log")
    }

    private var toolbar: some View {
        HStack(spacing: Space.md) {
            KitIcon(.branch, size: .md, tone: .secondary)
            KitText(L.s("log.title"), .smallStrong)
            KitText(model.snap.root ?? model.repo, .small, tone: .tertiary, truncation: .middle)
            Spacer(minLength: Space.md)
            KitButton(L.s("m12.range.button"), icon: .branch, variant: .ghost, disabled: model.snap.root == nil, id: "git.log.range") { Task { await model.openRange() } }
            if let remote = model.remote { RemoteToolbar(remote: remote) }
            if let worktrees = model.worktrees {
                KitButton(L.s("m3.wt.title"), icon: .worktree, variant: .ghost, disabled: model.snap.root == nil, id: "git.log.worktrees") { Task { await worktrees.show() } }
            }
            if model.push != nil {
                KitButton(L.s("git.m2.push.open"), icon: .send, variant: .ghost, disabled: model.snap.root == nil, id: "git.log.push") { Task { await model.openPush() } }
            }
            IconButton(.sidebarShow, label: model.previewOpen ? L.s("log.diff.hidePreview") : L.s("log.diff.showPreview"), id: "git.log.preview") { model.togglePreview() }
                .accessibilityValue(L.s(model.previewOpen ? "split.expanded" : "split.collapsed"))
        }
        .padding(.horizontal, Space.lg)
        .paneHeadHeight()
        .hairline(.bottom)
        .accessibilityElement(children: .contain)
    }

    @ViewBuilder private var content: some View {
        if let e = model.fatal {
            VStack(spacing: Space.md) {
                KitText(L.s("log.error.\(e)"), .body, tone: .secondary, lines: 3)
                KitButton(L.s("log.table.retry"), id: "git.log.retry") { model.reload() }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .accessibilityElement(children: .contain)
            .kitID("pane", "git.log.fatal")
        } else {
            GeometryReader { geo in
                let side = GitLogMetrics.clampSide(liveSide ?? CGFloat(sideWidth), total: geo.size.width)
                let refsW = GitLogMetrics.clampRefs(liveRefs ?? CGFloat(refsWidth), total: geo.size.width, side: side)
                HStack(spacing: 0) {
                    GitLogRefsToolbar(refs: model.refsModel)
                    if model.refsModel.open {
                        GitLogRefsView(refs: model.refsModel).frame(width: refsW)
                        Hairline(vertical: true)
                            .overlay {
                                SplitDivider(
                                    onDrag: { d in liveRefs = GitLogMetrics.clampRefs((liveRefs ?? CGFloat(refsWidth)) + d, total: geo.size.width, side: side) },
                                    onReset: { liveRefs = nil; refsWidth = Double(GitLogMetrics.refsDefault) }
                                )
                            }
                            .zIndex(1)
                            .onChange(of: liveRefs) { _, v in if let v { refsWidth = Double(v) } }
                    }
                    middle.frame(maxWidth: .infinity, maxHeight: .infinity)
                    Hairline(vertical: true)
                        .overlay {
                            SplitDivider(
                                onDrag: { d in liveSide = GitLogMetrics.clampSide((liveSide ?? CGFloat(sideWidth)) - d, total: geo.size.width) },
                                onReset: { liveSide = nil; sideWidth = Double(GitLogMetrics.sideDefault) }
                            )
                        }
                        .zIndex(1)
                        .onChange(of: liveSide) { _, v in if let v { sideWidth = Double(v) } }
                    GitLogSide(model: model).frame(width: side)
                }
            }
        }
    }

    @ViewBuilder private var middle: some View {
        GeometryReader { geo in
            let full = model.diffFull
            let diffH = geo.size.height * (1 - GitLogMetrics.clampFraction(previewSplit))
            VStack(spacing: 0) {
                if !full {
                    GitLogBranchBanners(refs: model.refsModel)
                    GitLogFilterBar(model: model)
                    GitLogTable(model: model).frame(maxHeight: .infinity)
                }
                if model.diffOpen {
                    if !full { LogRowDivider { previewSplit = GitLogMetrics.moved(previewSplit, by: $0, total: geo.size.height) } }
                    GitLogDiffPanel(model: model).frame(height: full ? nil : diffH).frame(maxHeight: full ? .infinity : nil)
                }
            }
        }
    }
}
