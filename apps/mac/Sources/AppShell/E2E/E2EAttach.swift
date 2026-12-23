import AppKit
import E2EBridge
import Foundation
import OrreryBridge
import Router

@MainActor
enum E2EAttach {
    static func resetPrefs() {
        #if ORRERY_E2E
        guard E2EEnv.parse({ ProcessInfo.processInfo.environment[$0] }) != nil, let id = Bundle.main.bundleIdentifier, id == "dev.ccm.orrery.shell" else { return }
        UserDefaults.standard.removePersistentDomain(forName: id)
        #endif
    }

    static func install(_ controller: AppController) {
        #if ORRERY_E2E
        let env = ProcessInfo.processInfo.environment
        guard let cfg = E2EEnv.parse({ env[$0] }), let dir = InstancePolicy.dataDir(env: env, defaults: CoreEnv.processDefaults()) else { return }
        let handle = E2ELauncher.start(env: cfg, dataDir: dir, hooks: hooks(controller), version: InstancePolicy.version)
        keep(handle)
        #endif
    }

    #if ORRERY_E2E
    private static var live: E2EServerHandle?

    private static func keep(_ h: E2EServerHandle?) {
        live = h
    }

    static func hooks(_ controller: AppController) -> E2EHostHooks {
        var h = E2EHostHooks()
        h.vm = { [weak controller] slice throws(E2EFailure) -> JSONValue in
            guard let app = controller?.app else { throw .notFound("app not ready") }
            return try vmSlice(slice, app: app)
        }
        h.coreHandle = { [weak controller] in controller?.core.liveHandle }
        h.openLink = { [weak controller] url throws(E2EFailure) -> JSONValue in
            try E2ESeed.openLink(url, links: controller?.links)
        }
        h.seed = { [weak controller] fixture, args throws(E2EFailure) -> JSONValue in
            try E2ESeed.run(fixture: fixture, args: args, app: controller?.app)
        }
        h.prefsGet = { [weak controller] key throws(E2EFailure) -> JSONValue in
            try E2EPrefs.get(key, app: controller?.app)
        }
        h.prefsSet = { [weak controller] key, value throws(E2EFailure) -> JSONValue in
            try E2EPrefs.set(key, value: value, app: controller?.app)
        }
        h.terminalText = { [weak controller] paneId throws(E2EFailure) -> [String] in
            guard let app = controller?.app else { throw .notFound("app not ready") }
            guard app.terminals.isSpawned(paneId) else { throw .notFound("no terminal view for pane \(paneId)") }
            return app.terminals.tail(paneId, lines: Int.max)
        }
        h.statusRead = { [weak controller] () throws(E2EFailure) -> JSONValue in
            guard let item = controller?.statusMenu else { throw .unsupported("no status item") }
            return item.e2eRead()
        }
        h.statusClick = { [weak controller] id throws(E2EFailure) -> JSONValue in
            guard let item = controller?.statusMenu else { throw .unsupported("no status item") }
            return try item.e2eClick(id)
        }
        return h
    }

    static func vmSlice(_ slice: String, app: AppModel) throws(E2EFailure) -> JSONValue {
        let snap = app.monitor.state.snapshot
        switch slice {
        case "page": return .obj(["page": .string("\(app.page)")])
        case "counts": return .obj(["terminals": .number(Double(snap.terminals.count)), "agents": .number(Double(snap.agents.count)), "activity": .number(Double(snap.activity.count)), "page": .string("\(app.page)")])
        case "snapshot": return E2EJSON.encode(snap)
        default: throw .badArgs("unknown slice \(slice), known: snapshot, page, counts")
        }
    }
    #endif
}
