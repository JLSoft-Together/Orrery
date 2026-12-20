import SwiftUI
import OrreryUI
import FeatureWorkspace

extension AppModel {
    public var rightSide: RightSideModel { workspace.rightSide }

    public var sideRightAllowed: Bool { page == .workspace && !compact && !focusMode }

    public var sideRightWidth: CGFloat? { sideRightAllowed ? rightSide.shownWidth : nil }

    public func toggleSideRight() {
        if compact || focusMode {
            showToast(ToastItem(.sidebarRight, title: L.s("side.blocked")))
            return
        }
        if page == .settings { closeSettings() }
        if page != .workspace {
            page = .workspace
            rightSide.setOpen(true)
        } else {
            rightSide.toggle()
        }
    }

    public func showSideRight(_ tab: RightSideTab) {
        if page == .settings { closeSettings() }
        page = .workspace
        rightSide.select(tab)
    }

    public var sideRoot: String? { toolCwd }

    func sideTab(_ tab: RightSideTab, root: String) -> PaneTab {
        PaneTab(id: sideTabId(tab, root: root), source: tab.source, title: L.s(tab.titleKey), cwd: root)
    }

    func sideTabId(_ tab: RightSideTab, root: String) -> String {
        "side-\(tab.rawValue)-\(root)"
    }

    func visibleSideTab(_ tab: RightSideTab, root: String) -> PaneTab {
        toolModels.keepSide(sideTabId(tab, root: root))
        return sideTab(tab, root: root)
    }

    func keepCurrentSide() {
        guard let root = sideRoot else { return }
        toolModels.keepSide(sideTabId(rightSide.tab, root: root))
    }
}

struct SideRightSlot: View {
    let app: AppModel
    let width: CGFloat

    var body: some View {
        RightSidePanel(model: app.rightSide, width: width) { tab in
            if let root = app.sideRoot {
                PaneContent(app: app, tab: app.visibleSideTab(tab, root: root), focused: false)
            } else {
                EmptyState(.sidebarRight, title: L.s("side.empty.title"), message: L.s("side.empty.message"))
                    .kitSurface(.surface)
            }
        }
        .task(id: "\(app.rightSide.tab.rawValue)|\(app.sideRoot ?? "")") { app.keepCurrentSide() }
    }
}
