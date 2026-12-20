import AppKit
import Foundation
import Observation
import OrreryBridge
import OrreryUI
import FeatureWorkspace

public enum TipSource: Sendable, Equatable {
    case key, mouse
}

public enum TipRouting {
    public static let showSeconds: Double = 10

    public static func action(for command: CommandId) -> String? {
        switch command {
        case .newShell: "newTab"
        case .splitRight: "split"
        case .closeTab: "closePane"
        case .needsYou: "attention"
        default: nil
        }
    }

    public static func focusAction(groupChanged: Bool, tabChanged: Bool, multiGroup: Bool) -> String? {
        if groupChanged { return multiGroup ? "focus" : nil }
        return tabChanged ? "tab" : nil
    }

    public static func source(of event: NSEvent.EventType?) -> TipSource? {
        switch event {
        case .keyDown: .key
        case .leftMouseDown, .leftMouseUp: .mouse
        default: nil
        }
    }
}

struct TipFocusSnapshot: Equatable {
    var group: String?
    var tab: String?
    var groups: Int
}

extension AppModel {
    public func perform(_ command: CommandId, via source: TipSource) {
        if let action = TipRouting.action(for: command) { recordTip(action, source) }
        perform(command)
    }

    public func closeTab(_ id: String, via source: TipSource) {
        recordTip("closePane", source)
        requestClose([id])
    }

    public func recordTip(_ action: String, _ source: TipSource) {
        switch source {
        case .mouse: settings.tips.mouse(action)
        case .key: settings.tips.key(action)
        }
    }

    func observeTips() {
        observeTipText()
        observeTipFocus(workspaceSnapshot)
    }

    var workspaceSnapshot: TipFocusSnapshot {
        TipFocusSnapshot(group: workspace.layout.focusedGroupId, tab: workspace.layout.focusedTab?.id, groups: workspace.layout.groups.count)
    }

    private func observeTipText() {
        withObservationTracking {
            _ = settings.tips.current
        } onChange: { [weak self] in
            Task { @MainActor [weak self] in
                self?.presentTip()
                self?.observeTipText()
            }
        }
    }

    private func observeTipFocus(_ before: TipFocusSnapshot) {
        let event = Box<NSEvent.EventType?>(nil)
        withObservationTracking {
            _ = workspace.layout.focusedGroupId
            _ = workspace.layout.focusedTab?.id
        } onChange: { [weak self] in
            event.value = MainActor.assumeIsolated { NSApp.currentEvent?.type }
            Task { @MainActor [weak self] in
                guard let self else { return }
                let after = self.workspaceSnapshot
                self.noteFocusChange(from: before, to: after, event: event.value)
                self.observeTipFocus(after)
            }
        }
    }

    func noteFocusChange(from before: TipFocusSnapshot, to after: TipFocusSnapshot, event: NSEvent.EventType?) {
        guard page == .workspace, let source = TipRouting.source(of: event) else { return }
        let action = TipRouting.focusAction(groupChanged: before.group != after.group, tabChanged: before.tab != after.tab, multiGroup: after.groups > 1)
        if let action { recordTip(action, source) }
    }

    func presentTip() {
        guard let text = settings.tips.text, let action = settings.tips.current else { return }
        Task { @MainActor [weak self] in
            for _ in 0..<16 {
                guard let self, self.settings.tips.current == action else { return }
                if self.toast == nil { break }
                try? await Task.sleep(for: .milliseconds(500))
            }
            guard let self, self.settings.tips.current == action, self.toast == nil else { return }
            self.showToast(ToastItem(.info, title: text, actionTitle: L.s("tips.gotIt"), seconds: TipRouting.showSeconds) { [weak self] in
                self?.settings.tips.dismiss()
            })
            try? await Task.sleep(for: .seconds(TipRouting.showSeconds))
            if self.settings.tips.current == action { self.settings.tips.dismiss() }
        }
    }
}

private final class Box<T>: @unchecked Sendable {
    var value: T
    init(_ value: T) { self.value = value }
}
