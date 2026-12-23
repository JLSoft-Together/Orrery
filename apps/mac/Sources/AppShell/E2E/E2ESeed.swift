import AppKit
import E2EBridge
import Foundation
import OrreryBridge
import OrreryUI
import Router

#if ORRERY_E2E
@MainActor
enum E2ESeed {
    static let maxPanes = 16

    static func run(fixture: String, args: JSONValue, app: AppModel?) throws(E2EFailure) -> JSONValue {
        switch fixture {
        case "monitor": return try E2EMonitorSeed.run(env: ProcessInfo.processInfo.environment)
        case "workspace":
            guard let app else { throw .notFound("app not ready") }
            return try workspace(args, app: app)
        default: throw .unsupported("seed \(fixture): no mac fixture")
        }
    }

    static func runAsync(fixture: String, args: JSONValue, app: AppModel?, env: [String: String] = ProcessInfo.processInfo.environment) async throws(E2EFailure) -> JSONValue {
        switch fixture {
        case "workspace" where args["waiting"]?.bool == true:
            guard let app else { throw .notFound("app not ready") }
            return try await agentWorkspace(count: try count(args), mode: "waiting", app: app, env: env)
        case "agent":
            guard let app else { throw .notFound("app not ready") }
            return try await agentWorkspace(count: try count(args), mode: args["status"]?.string ?? "idle", app: app, env: env)
        case "telegram-route":
            guard let app else { throw .notFound("app not ready") }
            return try await telegramRoute(args, channels: app.channels.channels)
        default: return try run(fixture: fixture, args: args, app: app)
        }
    }

    static func agentWorkspace(count n: Int, mode: String, app: AppModel, env: [String: String]) async throws(E2EFailure) -> JSONValue {
        try E2EAgentSeed.prepare(env: env, mode: mode)
        app.page = .workspace
        let cwd = realFolder(NSHomeDirectory())
        var ids: [String] = []
        var agent: JSONValue = .null
        for i in 0..<n {
            let id = app.workspace.layout.openShell(title: L.s("ws.shellTitle"), cwd: cwd, command: i == 0 ? E2EAgentSeed.preset : nil)
            ids.append(id)
            if i == 0 {
                agent = try await E2EAgentSeed.start(tab: id, cwd: cwd, mode: mode, app: app)
            } else {
                app.terminals.spawnNow(id, open: .shell(cwd: cwd), cwd: cwd, command: nil, palette: app.theme.terminalPalette)
                try await E2EAgentSeed.wait("shell did not start") { app.terminals.isLiveHub(id) }
            }
        }
        return .obj(["panes": .array(ids.map(JSONValue.string)), "agent": agent])
    }

    static func realFolder(_ path: String) -> String {
        guard let real = realpath(path, nil) else { return path }
        defer { free(real) }
        return String(cString: real)
    }

    static func telegramRoute(_ args: JSONValue, channels: any Channels) async throws(E2EFailure) -> JSONValue {
        guard let project = args["project"]?.string, project.hasPrefix("/"), let chat = args["chatId"]?.string, !chat.isEmpty else {
            throw .badArgs("seed telegram-route needs an absolute project and a chatId")
        }
        var input: [String: JSONValue] = ["project": .string(project), "chatId": .string(chat)]
        if let thread = args["threadId"] { input["threadId"] = thread }
        switch await channels.call("ccm:telegram-route-set", [.object(input)]) {
        case .success(let reply):
            guard reply["ok"]?.bool == true else { throw .badArgs("seed telegram-route refused: \(reply["error"]?.string ?? "failed")") }
            return .obj(["routed": .bool(true)])
        case .failure: throw .unsupported("seed telegram-route: the core is not ready")
        }
    }

    static func count(_ args: JSONValue) throws(E2EFailure) -> Int {
        let asked = args["panes"]?.int ?? 0
        let extra = args["addPane"]?.bool == true ? 1 : 0
        let total = max(asked + extra, 1)
        guard total <= maxPanes else { throw .badArgs("seed workspace opens at most \(maxPanes) panes") }
        return total
    }

    static func workspace(_ args: JSONValue, app: AppModel) throws(E2EFailure) -> JSONValue {
        let n = try count(args)
        app.page = .workspace
        let cwd = NSHomeDirectory()
        var ids: [JSONValue] = []
        for _ in 0..<n {
            ids.append(.string(app.workspace.layout.openShell(title: L.s("ws.shellTitle"), cwd: cwd)))
        }
        return .obj(["panes": .array(ids)])
    }

    static func openLink(_ url: String, links: LinkIntake?) throws(E2EFailure) -> JSONValue {
        guard let links else { throw .notFound("app not ready") }
        guard LinkRouter.route(url) != nil else { throw .badArgs("link is not routable") }
        let event = NSAppleEventDescriptor(eventClass: AEEventClass(kInternetEventClass), eventID: AEEventID(kAEGetURL), targetDescriptor: nil, returnID: AEReturnID(kAutoGenerateReturnID), transactionID: AETransactionID(kAnyTransactionID))
        event.setParam(NSAppleEventDescriptor(string: url), forKeyword: AEKeyword(keyDirectObject))
        links.handle(event, reply: NSAppleEventDescriptor.null())
        return .obj([:])
    }
}
#endif
