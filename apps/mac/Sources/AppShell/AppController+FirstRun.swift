import AppKit
import OrreryBridge
@preconcurrency import OrreryFFI
import OrreryUI

extension AppController {
    func claimIdentity() {
        CoreEnv.claim(CoreEnv.identity(releaseBuild: ReleaseBuild.compiled, bundleId: Bundle.main.bundleIdentifier, env: ProcessInfo.processInfo.environment))
        L.language = UserDefaults.standard.string(forKey: Prefs.language).flatMap(AppLanguage.init(rawValue:)) ?? .system
    }

    func firstRun() -> CoreLaunchPlan {
        guard CoreEnv.identity == .real else { return CoreLaunchPlan() }
        let env = ProcessInfo.processInfo.environment
        let defaults = CoreEnv.processDefaults()
        guard let dir = InstancePolicy.dataDir(env: env, defaults: defaults) else { return CoreLaunchPlan() }
        let port = CoreEnv.resolvedPort(env: env, defaults: defaults)
        if let stop = FirstRun().check(dataDir: dir, port: port) {
            CoreLog.line("error", "first start stopped")
            FirstRun.stopApp(FirstRun.message(stop))
        }
        guard CoreEnv.ownsRealData(.real, env: env) else { return CoreLaunchPlan() }
        var plan = CoreLaunchPlan()
        let move = SystemMoveEnv(dataDir: URL(fileURLWithPath: dir))
        plan.migrateBridges = CoreLaunchPlan.settled(bundle: move.bundle, home: move.home, moveAsked: move.markerExists)
        if FirstRun.needsLegacy(dataDir: dir, defaults: .standard) {
            let legacy = FirstRun.legacy(dataDir: dir, port: port ?? 0, store: .standard())
            FirstRun.seed(legacy, defaults: .standard)
            plan.legacy = legacy.values
        }
        return plan
    }
}
