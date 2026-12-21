import SwiftUI
import OrreryBridge
import OrreryUI

struct GitLogRefsToolbar: View {
    @Bindable var refs: GitLogRefsModel

    var body: some View {
        VStack(spacing: Space.xs) {
            IconButton(refs.open ? .sidebarHide : .sidebarShow, label: L.s(refs.open ? "log.refs.hide" : "log.refs.show"), id: "git.log.refs.toggle") { refs.open.toggle() }
                .accessibilityValue(L.s(refs.open ? "split.expanded" : "split.collapsed"))
            if refs.open {
                Hairline().frame(width: Space.x3)
                busyButton(.refresh, "log.branches.fetch", .fetch, id: "git.log.refs.fetch", enabled: refs.canWrite) { Task { await refs.fetch() } }
                busyButton(.down, "log.branches.update", .update, id: "git.log.refs.update", enabled: refs.canUpdate) { Task { await refs.update() } }
                IconButton(.search, label: L.s("log.branches.search"), id: "git.log.refs.search") { refs.searching.toggle() }
                    .accessibilityAddTraits(refs.searching ? .isSelected : [])
                IconButton(.more, label: L.s("log.branches.more"), id: "git.log.refs.more") { refs.menuOpen = true }
                    .kitMenuPopover(isPresented: $refs.menuOpen, entries: entries())
            }
            Spacer(minLength: 0)
        }
        .padding(.vertical, Space.xs)
        .frame(width: GitLogMetrics.toolbarWidth)
        .hairline(.trailing)
        .accessibilityElement(children: .contain)
        .kitID("toolbar", "git.log.refs")
    }

    @ViewBuilder private func busyButton(_ icon: Icon, _ key: String, _ kind: LogRefBusy, id: String, enabled: Bool, run: @escaping () -> Void) -> some View {
        if refs.busy == kind {
            ProgressView().controlSize(.small).frame(width: Size.control + 2, height: Size.control + 2)
                .accessibilityLabel(L.s(key))
        } else {
            IconButton(icon, label: L.s(key), id: id, action: run).disabled(!enabled)
        }
    }

    private func entries() -> [MenuEntry] {
        let t = refs.target
        return [
            MenuEntry(id: "new", title: L.s("log.branches.new"), icon: .plus, disabled: !refs.canWrite) { refs.askNewBranch() },
            MenuEntry(id: "compare", title: L.s("log.branches.compare"), icon: .diff, disabled: !refs.canCompare) { refs.compare() },
            MenuEntry(id: "favorite", title: L.s(t?.favorite == true ? "log.branches.unfavorite" : "log.branches.favorite"), icon: .star, disabled: t?.isBranch != true) { refs.toggleFavorite() },
            MenuEntry(id: "navigate", title: L.s("log.branches.navigate"), icon: .jump, disabled: t == nil) { refs.navigate() },
            MenuEntry(id: "delete", title: L.s("log.branches.delete"), icon: .trash, disabled: !refs.canDelete, destructive: true) { refs.askDelete() },
            MenuEntry(id: "expand", title: L.s("log.branches.expandAll"), icon: .chevronDown, separatorBefore: true) { refs.expandAll() },
            MenuEntry(id: "collapse", title: L.s("log.branches.collapseAll"), icon: .chevronRight) { refs.collapseAll() },
            MenuEntry(id: "group", title: L.s("log.branches.groupByFolder"), icon: refs.group ? .checkOn : .checkOff, separatorBefore: true) { refs.setGroup(!refs.group) },
            MenuEntry(id: "tags", title: L.s("log.branches.showTags"), icon: refs.tags ? .checkOn : .checkOff) { refs.setTags(!refs.tags) }
        ]
    }
}
