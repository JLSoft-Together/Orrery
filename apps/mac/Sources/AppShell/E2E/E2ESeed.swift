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
