import SwiftUI
import OrreryUI
import FeatureWorkspace

extension AppModel {
    public var rightSide: RightSideModel { workspace.rightSide }

    public var sideRightAllowed: Bool { page == .workspace && !compact && !focusMode }

    public var sideRightWidth: CGFloat? { sideRightAllowed ? rightSide.shownWidth : nil }

    public func toggleSideRight() {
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
        let id = "side-\(tab.rawValue)-\(root)"
        toolModels.keepSide(id)
        return PaneTab(id: id, source: tab.source, title: L.s(tab.titleKey), cwd: root)
    }
}

struct SideRightSlot: View {
    let app: AppModel
    let width: CGFloat

    var body: some View {
        RightSidePanel(model: app.rightSide, width: width) { tab in
            if let root = app.sideRoot {
                PaneContent(app: app, tab: app.sideTab(tab, root: root), focused: false)
            } else {
                EmptyState(.sidebarRight, title: L.s("side.empty.title"), message: L.s("side.empty.message"))
                    .kitSurface(.surface)
            }
        }
    }
}
