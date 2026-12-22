import AppKit
import OrreryBridge
import Router

extension AppController {
    public func shouldTerminate() -> NSApplication.TerminateReply {
        if ProcessInfo.processInfo.environment["ORRERY_SNAPSHOT_DIR"] != nil || quitApproved { return finishQuit() }
        guard let app, core.isUp else {
            guard QuitGuard.confirm(running: app?.runningPaneCount ?? 0) else {
                relaunch.cancel()
                return .terminateCancel
            }
            return finishQuit()
        }
        let flow = quitFlow ?? makeQuitFlow(app: app)
        quitFlow = flow
        return flow.begin() ? .terminateLater : .terminateCancel
    }

    func quitNow() {
        quitApproved = true
        if let quitFlow, quitFlow.asking { quitFlow.approve() } else { AppQuit.request() }
    }

    func restart() {
        guard relaunch.possible else { return }
        relaunch.arm()
        AppQuit.request()
    }

    func restartNow() {
        relaunch.arm()
        quitNow()
    }

    private func makeQuitFlow(app: AppModel) -> QuitFlow {
        let desk = app.editorDesk
        return QuitFlow(ports: QuitFlow.Ports(
            flush: {
                _ = await desk.keepDrafts()
                return await desk.flush()
            },
            ask: { [core] done in core.confirmQuit(done) },
            marks: { desk.marks },
            fallback: { [weak app] in QuitGuard.confirmUnanswered(running: app?.runningPaneCount ?? 0, unsaved: desk.dirtyCount) },
            settle: { [weak self] ok in self?.settleQuit(ok) }
        ))
    }

    func settleQuit(_ ok: Bool) {
        guard ok else {
            relaunch.cancel()
            AppQuit.reply(false)
            return
        }
        quitApproved = true
        if finishQuit() == .terminateNow { AppQuit.reply(true) }
    }

    private func finishQuit() -> NSApplication.TerminateReply {
        relaunch.quitApproved()
        statusMenu?.remove()
        return core.requestQuit { [weak self] in self?.app?.stop() }
    }
}
