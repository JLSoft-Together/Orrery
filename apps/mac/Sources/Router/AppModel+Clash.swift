import Foundation
import AppKit
import OrreryBridge
import OrreryUI
import FeatureWorkspace
import FeatureLaunch

extension WorkspaceHooks {
    func with(clashMenu: @escaping (PaneTab, [ClashFile]) -> [MenuEntry], queue: @escaping (PaneTab) -> Void, queueCount: @escaping (PaneTab) -> Int) -> WorkspaceHooks {
        var h = self
        h.clashMenu = clashMenu
        h.queue = queue
        h.queueCount = queueCount
        return h
    }
}

extension AppModel {
    static let clashKey = "ccm.mac.clashIgnore.v1"
    static let clashShown = 3

    var clashIgnored: [String] {
        get { defaults.stringArray(forKey: Self.clashKey) ?? [] }
        set { defaults.set(Array(newValue.suffix(ClashFinder.maxIgnored)), forKey: Self.clashKey) }
    }

    func clashIgnoredPaths(_ session: String) -> Set<String> {
        _ = clashRevision
        let prefix = "\(session)|"
        return Set(clashIgnored.filter { $0.hasPrefix(prefix) }.map { String($0.dropFirst(prefix.count)) })
    }

    func ignoreClash(session: String, paths: [String]) {
        var list = clashIgnored
        for p in paths {
            let key = ClashFinder.ignoreKey(session: session, path: p)
            if !list.contains(key) { list.append(key) }
        }
        clashIgnored = list
        clashRevision += 1
    }

    func pruneClashIgnored() {
        let live = Set(monitor.state.orderedTerminals.filter { !$0.isEnded }.map(\.id))
        let kept = clashIgnored.filter { key in key.split(separator: "|", maxSplits: 1).first.map { live.contains(String($0)) } ?? false }
        if kept.count != clashIgnored.count { clashIgnored = kept }
    }

    func clashMenu(_ tab: PaneTab, _ files: [ClashFile]) -> [MenuEntry] {
        guard let ref = tab.session else { return [] }
        var out: [MenuEntry] = files.prefix(Self.clashShown).map { f in
            MenuEntry(id: "f.\(f.path)", title: "\(Format.lastPathComponent(f.path) ?? f.path): \(L.f("ws.clash.also", f.others.joined(separator: ", ")))", icon: .file, disabled: true) {}
        }
        if files.count > Self.clashShown {
            out.append(MenuEntry(id: "more", title: L.f("ws.clash.more", files.count - Self.clashShown), icon: .more, disabled: true) {})
        }
        let paths = files.map(\.path)
        out.append(MenuEntry(id: "ignore", title: L.s("ws.clash.ignore"), icon: .close, separatorBefore: true) { [weak self] in
            self?.ignoreClash(session: ref.id, paths: paths)
        })
        if ref.isLocal, let cwd = tab.cwd {
            out.append(MenuEntry(id: "worktree", title: L.s("ws.clash.worktree"), icon: .worktree) { [weak self] in
                self?.showNewSession(preferring: cwd)
            })
        }
        return out
    }

    func showNewSession(preferring cwd: String) {
        overlay = .newSession(NewSessionModel(machines: launchMachines(), preferredProject: cwd, defaults: defaults, git: git))
    }

    func observeClashes() {
        if !monitor.isStale, !monitor.state.terminals.isEmpty { pruneClashIgnored() }
        guard settings.clashToast else { return }
        var fresh: [String] = []
        for t in monitor.state.orderedTerminals where !t.isEnded {
            for f in ClashFinder.find(session: t.id, state: monitor.state, ignored: clashIgnoredPaths(t.id)) {
                let key = ClashFinder.ignoreKey(session: t.id, path: f.path)
                if seenClashes.insert(key).inserted { fresh.append(t.displayName) }
            }
        }
        guard clashPrimed else {
            clashPrimed = true
            return
        }
        if let first = fresh.first {
            showToast(ToastItem(.clash, title: L.f("ws.clash.toast", first), tone: .status(.waiting)))
        }
    }
}
