import AppKit
import SwiftUI
import OrreryBridge
import OrreryUI

public enum GitLogPaths {
    public static func relative(root: String, abs: String) -> String? {
        let r = root.hasSuffix("/") ? String(root.dropLast()) : root
        guard abs.hasPrefix(r + "/") else { return nil }
        return String(abs.dropFirst(r.count + 1))
    }
}

extension GitLogModel {
    public func addPath(_ abs: String) {
        guard let rel = GitLogPaths.relative(root: snap.root ?? repo, abs: abs) else {
            note = GitNote(text: L.s("log.filter.outside"), error: true)
            return
        }
        note = nil
        guard !filters.paths.contains(rel) else { return }
        setFilters(["paths": filters.paths + [rel]])
    }

    func pick(_ key: String, _ value: String?) {
        let v = value ?? ""
        setFilters([key: v.isEmpty ? (NSNull() as Any) : v])
    }

    public func removePath(_ path: String) {
        setFilters(["paths": filters.paths.filter { $0 != path }])
    }

    func branchOptions() -> [SelectOption] {
        var out = [SelectOption("", L.s("log.filter.allBranches")), SelectOption("HEAD", L.s("log.refs.head"))]
        out += (snap.refs?.all ?? []).map { SelectOption($0.ref, $0.name) }
        if let b = filters.branch, !b.isEmpty, !out.contains(where: { $0.value == b }) {
            out.append(SelectOption(b, b.replacingOccurrences(of: #"^refs/(heads|remotes|tags)/"#, with: "", options: .regularExpression)))
        }
        return out
    }

    func userOptions() -> [SelectOption] {
        let me = snap.refs?.me
        var out = [SelectOption("", L.s("log.filter.anyUser"))]
        if let me, !me.isEmpty { out.append(SelectOption(me, L.f("log.filter.me", me))) }
        out += snap.authors.filter { $0 != me }.map { SelectOption($0, $0) }
        return out
    }

    func dateOptions() -> [SelectOption] {
        GitLogFilters.datePresets.map { SelectOption($0, L.s("log.filter.dates.\($0)")) }
    }
}

struct GitLogFilterBar: View {
    @Bindable var model: GitLogModel

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: Space.sm) {
                KitTextField(L.s("log.filter.text"), text: Binding(get: { model.filters.text }, set: { model.setFilters(["text": $0]) }), icon: .search, id: "git.log.text")
                    .frame(minWidth: GitLogMetrics.textMin)
                FilterChip(L.s("log.filter.regex"), selected: model.filters.regex) { model.setFilters(["regex": !model.filters.regex]) }
                    .kitID("chip", "git.log.regex")
                FilterChip(L.s("log.filter.matchCase"), selected: model.filters.matchCase) { model.setFilters(["matchCase": !model.filters.matchCase]) }
                    .kitID("chip", "git.log.matchCase")
                if model.filters.hasAny {
                    KitButton(L.s("log.filter.clear"), icon: .close, variant: .ghost, id: "git.log.clear") { model.clearFilters() }
                }
                IconButton(.refresh, label: L.s("log.filter.refresh"), id: "git.log.refresh") { model.reload() }
            }
            .padding(.horizontal, Space.md)
            .paneHeadHeight()
            HStack(spacing: Space.sm) {
                KitSelect(L.s("log.filter.branch"), id: "git.log.branch", placeholder: L.s("log.filter.branch"), options: model.branchOptions(), selection: Binding(
                    get: { model.filters.branch ?? "" }, set: { model.pick("branch", $0) }
                ))
                .frame(maxWidth: GitLogMetrics.branchMax)
                KitSelect(L.s("log.filter.user"), id: "git.log.user", placeholder: L.s("log.filter.user"), options: model.userOptions(), selection: Binding(
                    get: { model.filters.author ?? "" }, set: { model.pick("author", $0) }
                ))
                .frame(maxWidth: GitLogMetrics.userMax)
                KitSelect(L.s("log.filter.date"), id: "git.log.date", placeholder: L.s("log.filter.date"), options: model.dateOptions(), selection: Binding(
                    get: { model.filters.date }, set: { model.setFilters(["date": $0 ?? "any"]) }
                ))
                .frame(maxWidth: GitLogMetrics.dateMax)
                KitMenuButton(pathTitle, icon: .folder, variant: .ghost, entries: pathEntries)
                    .accessibilityLabel(L.s("log.filter.paths"))
                    .accessibilityValue(model.filters.paths.isEmpty ? L.s("log.filter.anyPath") : pathTitle)
                    .kitID("menu", "git.log.paths")
                Spacer(minLength: 0)
                if model.flat {
                    KitText(L.s("log.filter.flatNote"), .caption, tone: .tertiary).help(L.s("log.filter.flatNote"))
                }
            }
            .padding(.horizontal, Space.md)
            .padding(.bottom, Space.sm)
            if model.filters.date == "custom" { range }
            if let note = model.note {
                InlineNote(note.text, tone: note.error ? .status(.waiting) : .secondary, icon: note.error ? .error : .done) { model.note = nil }
            }
        }
        .hairline(.bottom)
        .accessibilityElement(children: .contain)
        .kitID("toolbar", "git.log.filters")
    }

    private var range: some View {
        HStack(spacing: Space.sm) {
            KitText(L.s("log.filter.from"), .small, tone: .tertiary)
            KitTextField("YYYY-MM-DD", text: Binding(get: { model.filters.from }, set: { model.setFilters(["from": $0]) }), id: "git.log.from").frame(width: GitLogMetrics.dateField)
                .accessibilityElement(children: .contain).accessibilityLabel(L.s("log.filter.from"))
            KitText(L.s("log.filter.to"), .small, tone: .tertiary)
            KitTextField("YYYY-MM-DD", text: Binding(get: { model.filters.to }, set: { model.setFilters(["to": $0]) }), id: "git.log.to").frame(width: GitLogMetrics.dateField)
                .accessibilityElement(children: .contain).accessibilityLabel(L.s("log.filter.to"))
            Spacer(minLength: 0)
        }
        .padding(.horizontal, Space.md)
        .padding(.bottom, Space.sm)
    }

    private var pathTitle: String {
        let paths = model.filters.paths
        switch paths.count {
        case 0: return L.s("log.filter.paths")
        case 1: return paths[0]
        default: return L.f("log.filter.pathsN", paths.count)
        }
    }

    private var pathEntries: [MenuEntry] {
        var out = [MenuEntry(id: "any", title: L.s("log.filter.anyPath"), icon: .list, disabled: model.filters.paths.isEmpty) { model.setFilters(["paths": [String]()]) }]
        out += model.filters.paths.map { p in MenuEntry(id: "rm:\(p)", title: L.f("log.filter.removePath", p), icon: .close) { model.removePath(p) } }
        out.append(MenuEntry(id: "file", title: L.s("log.filter.addFile"), icon: .file, separatorBefore: true) { pick(folder: false) })
        out.append(MenuEntry(id: "folder", title: L.s("log.filter.addFolder"), icon: .folder) { pick(folder: true) })
        return out
    }

    private func pick(folder: Bool) {
        let panel = NSOpenPanel()
        panel.canChooseFiles = !folder
        panel.canChooseDirectories = folder
        panel.allowsMultipleSelection = false
        panel.directoryURL = URL(fileURLWithPath: model.snap.root ?? model.repo)
        guard panel.runModal() == .OK, let url = panel.url else { return }
        model.addPath(url.path)
    }
}
