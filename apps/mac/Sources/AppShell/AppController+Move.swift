import AppKit
import OrreryBridge
import OrreryUI

extension AppController {
    func offerMove() {
        let vars = ProcessInfo.processInfo.environment
        guard let dir = InstancePolicy.dataDir(env: vars, defaults: CoreEnv.processDefaults()) else { return }
        let env = SystemMoveEnv(dataDir: URL(fileURLWithPath: dir))
        guard MoveToApplications.shouldOffer(packaged: env.packaged, bundle: env.bundle, home: env.home, asked: env.markerExists) else { return }
        let texts = MoveTexts(
            title: HostL10n.t("host.move.title"), detail: HostL10n.t("host.move.detail"),
            confirm: HostL10n.t("host.move.confirm"), later: HostL10n.t("host.move.later")
        )
        let slot = core.slot
        Task { @MainActor [weak self] in
            guard await slot.wait() != nil else { return }
            try? await Task.sleep(for: .seconds(1))
            let moved = await Task.detached { MoveToApplications.offer(env: env, texts: texts, now: UInt64(Date().timeIntervalSince1970)) }.value
            guard let moved, let self, self.armMove(to: moved, env: env, pid: ProcessInfo.processInfo.processIdentifier, vars: vars) else { return }
            AppQuit.request()
        }
    }

    func armMove(to target: URL, env: any MoveEnv, pid: Int32, vars: [String: String]) -> Bool {
        guard let command = Relaunch.command(bundle: target, pid: pid, env: vars) else { return false }
        relaunch.arm(command) { MoveToApplications.trashOriginal(env: env, now: UInt64(Date().timeIntervalSince1970) + 1) }
        return true
    }
}
