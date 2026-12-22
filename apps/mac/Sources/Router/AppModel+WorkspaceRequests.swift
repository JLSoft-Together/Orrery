import Foundation
import Observation
import OrreryBridge
import OrreryUI
import FeatureFiles
import FeatureRun
import FeatureWorkspace

extension AppModel {
    public func drainPaneRequests() {
        guard let batch = paneRequests.take?() else { return }
        for item in batch.items { perform(item) }
        guard paneRequests.seq != batch.seq || !batch.items.isEmpty else { return }
        paneRequests.seq = batch.seq
        pushCoreContexts()
    }

    public func revealCorePane(_ key: String) {
        drainPaneRequests()
        guard let tab = tab(core: key) else { return }
        showTab(tab.id)
    }

    func tab(core key: String) -> PaneTab? {
        let tabs = workspace.layout.allTabs
        return tabs.first { terminals.paneId($0.id) == key } ?? tabs.first { $0.coreKey == key } ?? tabs.first { $0.id == key }
    }

    private func showTab(_ id: String) {
        page = .workspace
        reveal(id)
    }

    private func perform(_ request: PaneRequest) {
        switch request {
        case .open(let o):
            guard tab(core: o.key) == nil, let id = open(o) else { return }
            if o.reveal { showTab(id) }
        case .close(let key, let confirm):
            guard let id = tab(core: key)?.id else { return }
            if confirm { askClose(id) } else { gate(.close([id])) }
        case .rename(let key, let name):
            guard let id = tab(core: key)?.id else { return }
            if !workspace.layout.renameTab(id, to: name) { workspace.layout.resetTabName(id) }
        case .move(let key, let group):
            guard let id = tab(core: key)?.id else { return }
            workspace.layout.moveBackground(id, to: group)
        case .show(let key, let path, let line, let focus):
            guard let tab = tab(core: key) else { return }
            if let path { point(tab, at: path, line: line) }
            if focus { showTab(tab.id) }
        case .wake(let key):
            guard let tab = tab(core: key) else { return }
            terminals.wakeNow(tab.id, cwd: tab.cwd, command: tab.command, processId: tab.session.flatMap { session($0)?.processId }, palette: theme.terminalPalette)
        }
    }

    private func open(_ o: PaneOpenRequest) -> String? {
        switch o.kind {
        case .term: return openTerm(o)
        case .file:
            guard let path = o.path, path.hasPrefix("/") else { return nil }
            let inside = o.cwd.flatMap { root in ProjectPath.inside(path, root: root).map { (root, $0) } }
            let (root, full) = inside ?? ((path as NSString).deletingLastPathComponent, path)
            let tab = tool(.files, key: o.key, title: "files.tab", cwd: root, group: o.group)
            if let tab { point(tab, at: full, line: o.line) }
            return tab?.id
        case .changes:
            let tab = o.cwd.flatMap { tool(.changes, key: o.key, title: "changes.tab", cwd: $0, group: o.group) }
            if let tab, let path = o.path { point(tab, at: path, line: nil) }
            return tab?.id
        case .log: return o.cwd.flatMap { tool(.log, key: o.key, title: "log.tab", cwd: $0, group: o.group) }?.id
        case .run, .browser: return nil
        }
    }

    private func openTerm(_ o: PaneOpenRequest) -> String? {
        let provider = Provider(rawValue: o.preset)
        guard o.preset == "shell" || provider == .claude || provider == .codex else { return nil }
        var command: String?
        if let provider, provider != .shell {
            command = o.resume.map { HistoryResumePlan.command(provider: provider, sessionId: $0) } ?? provider.rawValue
        }
        let id: String
        if o.resume != nil, let asleep = workspace.layout.allTabs.first(where: { $0.command == command && terminals.deferredIds.contains($0.id) }) {
            id = asleep.id
            workspace.layout.setCoreKey(id, o.key)
        } else {
            let title = command == nil ? L.s("ws.shellTitle") : L.s("launch.agent.\(o.preset)")
            id = workspace.layout.openBackground(.shell, title: title, cwd: o.cwd, command: command, coreKey: o.key, group: o.group)
        }
        terminals.spawnNow(id, open: .requested(o), cwd: o.cwd, command: command, palette: theme.terminalPalette)
        return id
    }

    private func tool(_ source: PaneSource, key: String, title: String, cwd: String, group: String?) -> PaneTab? {
        let id: String
        if let old = workspace.layout.allTabs.first(where: { $0.source == source && $0.cwd == cwd }) {
            id = old.id
            if old.coreKey == nil { workspace.layout.setCoreKey(id, key) }
        } else {
            id = workspace.layout.openBackground(source, title: L.f(title, Format.lastPathComponent(cwd) ?? cwd), cwd: cwd, coreKey: key, group: group)
        }
        return workspace.layout.allTabs.first { $0.id == id }
    }

    private func point(_ tab: PaneTab, at path: String, line: Int?) {
        switch tab.source {
        case .files:
            let model = filesModel(for: tab)
            Task {
                await model.start()
                await model.open(path)
                if let line { model.reveal(path: path, line: line) }
            }
        case .changes:
            let model = changesModel(for: tab)
            let base = (tab.cwd ?? "") + "/"
            let relative = path.hasPrefix(base) ? String(path.dropFirst(base.count)) : path
            Task {
                await model.load()
                await model.select(relative)
            }
        default: break
        }
    }

    private func askClose(_ id: String) {
        guard !paneRequests.asks.contains(id) else { return }
        paneRequests.asks.append(id)
        presentNextAsk()
    }

    private func presentNextAsk() {
        paneRequests.asks.removeAll { id in !workspace.layout.allTabs.contains { $0.id == id } }
        guard let id = paneRequests.asks.first else { return }
        if overlay == nil {
            paneRequests.asks.removeFirst()
            let title = workspace.layout.allTabs.first { $0.id == id }?.title ?? ""
            presentConfirm(ConfirmRequest(
                icon: .close, title: L.f("ws.close.busy.title.one", 1), message: CloseFlow.listing([title]),
                confirmTitle: L.f("ws.close.busy.confirm.one", 1), destructive: true
            ) { [weak self] in
                self?.overlay = nil
                self?.gate(.close([id]))
            })
        }
        guard !paneRequests.asks.isEmpty, !paneRequests.watching else { return }
        paneRequests.watching = true
        withObservationTracking {
            _ = overlay
        } onChange: { [weak self] in
            Task { @MainActor [weak self] in
                self?.paneRequests.watching = false
                self?.presentNextAsk()
            }
        }
    }
}
