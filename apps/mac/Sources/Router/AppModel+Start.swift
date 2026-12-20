import Foundation
import OrreryBridge
import OrreryUI
import FeatureWorkspace

extension AppPage {
    var titleKey: String? {
        switch self {
        case .run: "run.title"
        case .devices: "devices.title"
        case .disk: "disk.title"
        case .history: "history.title"
        case .settings: "settings.title"
        default: nil
        }
    }
}

extension AppModel {
    public var windowTitle: String {
        if page == .inbox { return "Orrery: " + L.s("inbox.title") }
        if page == .orbit { return "Orrery: " + L.s("orbit.title") }
        if page == .usage { return "Orrery: " + L.s("usage.title") }
        if let key = page.titleKey { return "Orrery: " + L.s(key) }
        guard let tab = workspace.focusedTab else { return "Orrery" }
        let h = header(for: tab)
        let parts = [h.project, h.branch].compactMap { $0 }
        return parts.isEmpty ? "Orrery" : "Orrery: " + parts.joined(separator: " / ")
    }

    public static let startDeadline: TimeInterval = 5

    public func showToast(_ item: ToastItem) {
        toasts.task?.cancel()
        toast = item
        let id = item.id
        let seconds = item.seconds
        toasts.task = Task { [weak self] in
            try? await Task.sleep(for: .seconds(seconds))
            guard !Task.isCancelled, let self, self.toast?.id == id else { return }
            self.toast = nil
        }
    }

    public func dismissToast() {
        toasts.task?.cancel()
        toast = nil
    }

    func toastClosed(_ title: String) {
        guard workspace.layout.canReopen else { return }
        showToast(ToastItem(.close, title: L.f("toast.paneClosed", title), actionTitle: L.s("toast.undo")) { [weak self] in
            self?.reopenClosed()
        })
    }

    func scheduleStartLayout() {
        guard !started else { return }
        started = true
        guard layouts.startLayout != nil || (restoreMode != .off && restore.previous != nil) else { return }
        Task { [weak self] in
            let deadline = Date().addingTimeInterval(Self.startDeadline)
            while Date() < deadline {
                guard let self else { return }
                if !self.monitor.state.terminals.isEmpty { break }
                try? await Task.sleep(for: .milliseconds(100))
            }
            guard let self else { return }
            if self.layouts.startLayout != nil {
                self.restoreStartLayout()
            } else {
                await self.offerRestore()
            }
        }
    }

    public var runningPaneCount: Int {
        let open = Set(workspace.layout.allTabs.map(\.id))
        return terminals.runningIds.filter { open.contains($0) }.count
    }

    public func restoreStartLayout() {
        guard workspace.layout.isEmpty, overlay == nil, let saved = layouts.startLayout else { return }
        openLayout(saved)
    }
}
