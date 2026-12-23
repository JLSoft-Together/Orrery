import AppKit
import OrreryBridge
import OrreryUI

struct MoveDoors {
    var ask: @MainActor (URL) -> Bool = MoveDoors.alert
    var quit: @MainActor () -> Void = AppQuit.request
    var later: @MainActor (@escaping @MainActor @Sendable () -> Void) -> Void = MoveDoors.nextTurn

    @MainActor
    static func alert(_ target: URL) -> Bool {
        let a = NSAlert()
        a.messageText = L.s("move.done.title")
        a.informativeText = L.f("move.done.detail", target.path)
        a.addButton(withTitle: L.s("move.done.reopen"))
        a.addButton(withTitle: L.s("move.done.later"))
        return a.runModal() == .alertFirstButtonReturn
    }

    @MainActor
    static func nextTurn(_ body: @escaping @MainActor @Sendable () -> Void) {
        RunLoop.main.perform(inModes: [.common]) {
            MainActor.assumeIsolated { body() }
        }
    }
}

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
            self.moveDoors.quit()
        }
    }

    func armMove(to target: URL, env: any MoveEnv, pid: Int32, vars: [String: String]) -> Bool {
        guard let command = Relaunch.command(bundle: target, pid: pid, env: vars) else { return false }
        relaunch.arm(command, ready: { env.runnable(target) }) { MoveToApplications.trashOriginal(env: env, now: UInt64(Date().timeIntervalSince1970) + 1) }
        return true
    }

    func quitCancelled() {
        let target = relaunch.armed ? relaunch.movedTo : nil
        relaunch.cancel()
        guard let target else { return }
        moveDoors.later { [weak self] in
            guard let self, self.moveDoors.ask(target) else { return }
            self.relaunch.arm()
            self.moveDoors.quit()
        }
    }
}
