import E2EBridge
import FeatureNotify
import Foundation
import OrreryBridge
import Router

#if ORRERY_E2E
@MainActor
final class E2ENotices {
    static let max = 64
    static let closeWait = Duration.seconds(10)

    private var order: [String] = []
    private var rows: [String: CapturedNotice] = [:]
    private var tabs: [String: String] = [:]

    func keep(_ notice: CapturedNotice) {
        let id = notice.identifier
        order.removeAll { $0 == id }
        order.append(id)
        rows[id] = notice
        while order.count > Self.max {
            let gone = order.removeFirst()
            rows[gone] = nil
            tabs[gone] = nil
        }
    }

    static func tab(of notice: CapturedNotice, app: AppModel) async -> String? {
        let tabs = app.workspace.layout.allTabs
        if let pane = notice.info["pane"] { return tabs.first { app.terminals.paneId($0.id) == pane }?.id }
        guard let session = notice.info["session"], let pid = app.monitor.state.orderedTerminals.first(where: { $0.id == session })?.processId,
              let pane = await app.terminals.hub?.ownerOf(pid) else { return nil }
        return tabs.first { app.terminals.paneId($0.id) == pane }?.id
    }

    static func action(for notice: CapturedNotice) -> String? {
        [NoticePlanner.replyAction, UserNotificationPoster.replyAction].first { notice.actions.contains($0) }
    }

    static func answer(accepted: Bool, reason: String?, tab: String?) -> JSONValue {
        var out: [String: JSONValue] = ["accepted": .bool(accepted)]
        if let reason { out["reason"] = .string(reason) }
        if let tab { out["paneId"] = .string(tab) }
        return .object(out)
    }

    func reply(id: String, text: String, op: String?, app: AppModel?, poster: UserNotificationPoster?) async throws(E2EFailure) -> JSONValue {
        guard let app, let poster else { throw .notFound("app not ready") }
        guard let notice = rows[id] else { throw .notFound("no notification \(id)") }
        var tab = tabs[id]
        if tab == nil { tab = await Self.tab(of: notice, app: app) }
        tabs[id] = tab
        guard let action = Self.action(for: notice) else { return Self.answer(accepted: false, reason: "no-reply-action", tab: tab) }
        if op == "close-pane" {
            guard let tab else { throw .notFound("no pane for notification \(id)") }
            try await close(tab, app: app)
        }
        guard let task = await poster.route(action: action, info: notice.info, text: text) else {
            return Self.answer(accepted: false, reason: "ignored", tab: tab)
        }
        var reason = await task.value
        if reason != nil, let tab, !app.workspace.layout.allTabs.contains(where: { $0.id == tab }) { reason = "pane-closed" }
        return Self.answer(accepted: reason == nil, reason: reason, tab: tab)
    }

    private func close(_ tab: String, app: AppModel) async throws(E2EFailure) {
        app.closeTab(tab)
        let deadline = ContinuousClock.now + Self.closeWait
        while app.workspace.layout.allTabs.contains(where: { $0.id == tab }) || app.terminals.paneId(tab) != nil {
            guard ContinuousClock.now < deadline else { throw E2EFailure(.timeout, "pane did not close", timeoutMs: 10_000) }
            try? await Task.sleep(for: .milliseconds(100))
        }
        try? await Task.sleep(for: .seconds(1))
    }
}
#endif
