import AppKit
import Darwin
import OrreryBridge
import FeatureOrbit

extension AppModel {
    func openWorkspaceFromMonitor() {
        page = .workspace
    }

    func jumpToExternalTerminal(_ ref: SessionRef) -> Bool {
        guard ref.isLocal, !monitor.isStale, let pid = session(ref)?.processId else { return false }
        let me = Int(getpid())
        let owner = ExternalOwner.find(from: pid, parent: Self.parentPid, isApp: { Self.regularApp($0) != nil })
        guard let owner, owner != me, let app = Self.regularApp(owner) else { return false }
        NSApp.yieldActivation(to: app)
        return app.activate(from: NSRunningApplication.current, options: [])
    }

    static func regularApp(_ pid: Int) -> NSRunningApplication? {
        guard let app = NSRunningApplication(processIdentifier: pid_t(pid)), app.activationPolicy == .regular else { return nil }
        return app
    }

    static func parentPid(_ pid: Int) -> Int? {
        var info = proc_bsdinfo()
        let size = Int32(MemoryLayout<proc_bsdinfo>.size)
        guard proc_pidinfo(pid_t(pid), PROC_PIDTBSDINFO, 0, &info, size) == size else { return nil }
        return Int(info.pbi_ppid)
    }
}
