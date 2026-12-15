import AppKit
import SwiftTerm
import OrreryUI

@MainActor
public final class TerminalRegistry {
    private var views: [String: LocalProcessTerminalView] = [:]
    private var applied: [String: Palette] = [:]
    public var fontSize: CGFloat = 13

    public init() {}

    public var count: Int { views.count }

    public func view(for tabId: String, cwd: String?, palette: Palette) -> LocalProcessTerminalView {
        if let v = views[tabId] {
            apply(palette, to: v, id: tabId)
            return v
        }
        let v = LocalProcessTerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        v.font = FontRegistry.codeFont(size: fontSize)
        v.optionAsMetaKey = false
        apply(palette, to: v, id: tabId)
        views[tabId] = v
        let shell = Self.loginShell()
        let dir = Self.directory(cwd)
        var env = ProcessInfo.processInfo.environment
        env["TERM"] = "xterm-256color"
        env["COLORTERM"] = "truecolor"
        env["TERM_PROGRAM"] = "Orrery"
        for key in env.keys where key.hasPrefix("CLAUDE_CODE_") || key.hasPrefix("CODEX_") || key.hasPrefix("ORRERY_") { env[key] = nil }
        let pairs = env.map { "\($0.key)=\($0.value)" }
        let name = "-" + (shell as NSString).lastPathComponent
        v.startProcess(executable: shell, args: [], environment: pairs, execName: name, currentDirectory: dir)
        return v
    }

    public func close(_ tabId: String) {
        guard let v = views.removeValue(forKey: tabId) else { return }
        applied[tabId] = nil
        v.terminate()
        v.removeFromSuperview()
    }

    public func closeAll() {
        for id in Array(views.keys) { close(id) }
    }

    public func retheme(_ palette: Palette) {
        for (id, v) in views { apply(palette, to: v, id: id) }
    }

    private func apply(_ p: Palette, to v: LocalProcessTerminalView, id: String) {
        guard applied[id] != p else { return }
        applied[id] = p
        v.nativeBackgroundColor = p.well.nsColor
        v.nativeForegroundColor = p.wellInk.nsColor
        v.caretColor = p.wellInk.with(alpha: 0.8).nsColor
        v.selectedTextBackgroundColor = p.wellSelection.nsColor
        v.installColors(p.ansi.map { c in
            TermColor(red: c.red16, green: c.green16, blue: c.blue16)
        })
    }

    static func loginShell() -> String {
        if let s = ProcessInfo.processInfo.environment["SHELL"], FileManager.default.isExecutableFile(atPath: s) { return s }
        return "/bin/zsh"
    }

    static func directory(_ cwd: String?) -> String {
        var isDir: ObjCBool = false
        if let cwd, FileManager.default.fileExists(atPath: cwd, isDirectory: &isDir), isDir.boolValue { return cwd }
        return FileManager.default.homeDirectoryForCurrentUser.path
    }
}

typealias TermColor = SwiftTerm.Color
