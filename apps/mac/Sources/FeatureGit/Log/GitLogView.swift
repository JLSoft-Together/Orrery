import SwiftUI
import OrreryBridge
import OrreryUI

public struct GitLogView: View {
    @Bindable var model: GitLogModel
    @AppStorage(GitLogMetrics.widthKey()) private var sideWidth = Double(GitLogMetrics.sideDefault)
    @AppStorage(GitLogMetrics.previewKey()) private var previewSplit = 0.45
    @State private var liveSide: CGFloat?

    public init(model: GitLogModel) {
        self.model = model
    }

    public var body: some View {
        VStack(spacing: 0) {
            toolbar
            content
        }
        .kitSurface(.surface)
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
            IconButton(.sidebarShow, label: model.previewOpen ? L.s("log.diff.hidePreview") : L.s("log.diff.showPreview"), id: "git.log.preview") { model.togglePreview() }
                .accessibilityValue(L.s(model.previewOpen ? "split.expanded" : "split.collapsed"))
        }
        .padding(.horizontal, Space.lg)
        .frame(height: Size.paneHead)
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
                HStack(spacing: 0) {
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
