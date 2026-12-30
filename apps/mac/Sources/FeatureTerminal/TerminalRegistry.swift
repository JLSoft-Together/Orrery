import AppKit
import SwiftTerm
import OrreryUI
import OrreryBridge

@MainActor
public final class TerminalRegistry {
    var views: [String: TerminalView] = [:]
    var freqModels: [String: FreqCommandsModel] = [:]
    private var applied: [String: Palette] = [:]
    private var woken: Set<String> = []
    private var deferred: Set<String> = []
    var reopen: [String: HubOpen] = [:]
    private var startup: [String: String] = [:]
    var checks: [String: CheckRun] = [:]
    public var hub: (any TerminalHub)?
    public var theme: ThemeStore?
    public let problemScan = TermProblemScanner()
    public var onPaneReady: (@MainActor (String) -> Void)?
    public var onMarks: (@MainActor (String) -> Void)?
    public var onWake: (@MainActor (String) -> Void)?
    public var onHistory: (@MainActor (String) -> Void)?
    public var onCommands: (@MainActor (String, [HubHistoryEntry]) -> Void)?
    public var onFinished: (@MainActor (String, [HubCommand]) -> Void)?
    private var historySeen: [String: UInt64] = [:]
    var finishedSeen: [String: UInt64] = [:]
    public let cmdHistWriter = CmdHistWriter(tombstones: CmdHistTombstones(defaults: .standard))
    public var onNotice: (@MainActor (String, TermNotice) -> Void)?
    public var onAgentPaste: (@MainActor (String) -> Void)?
    public var hasAgent: (@MainActor (Int) -> Bool)?
    private var lastParked: Set<String> = []
    public var onOpenFile: (@MainActor (String, Int?, Int?) -> Void)?
    public static let fontRange = 10...22
    public var fontSize: CGFloat = Dim.Terminal.fontSize {
        didSet {
            guard fontSize != oldValue else { return }
            for v in views.values { TermTheme.applyFont(size: fontSize, to: v) }
        }
    }

    public func refreshFonts() {
        for v in views.values { TermTheme.applyFont(size: fontSize, to: v) }
    }

    public init(fontSize: Int = Int(Dim.Terminal.fontSize)) {
        self.fontSize = CGFloat(min(max(fontSize, Self.fontRange.lowerBound), Self.fontRange.upperBound))
    }

    public var count: Int { views.count }

    public func view(for tabId: String, cwd: String?, command: String? = nil, processId: Int? = nil, palette: Palette) -> TerminalView {
        if let v = views[tabId] {
            apply(palette, to: v, id: tabId)
            return v
        }
        materialize(tabId)
        let script = startup.removeValue(forKey: tabId)
        let check = checks[tabId]
        if let hub, script == nil, processId != nil || reopen[tabId] != nil || HubPlan.open(owner: nil, hasSession: false, cwd: cwd, command: command) != nil {
            return hubView(tabId: tabId, hub: hub, cwd: cwd, command: command, processId: processId, palette: palette)
        }
        let v = LocalProcessTerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        TermTheme.applyFont(size: fontSize, to: v)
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
        let args = script.map { dir == cwd ? (check == nil ? Self.startupArgs(script: $0, shell: shell) : Self.checkArgs(script: $0)) : [] } ?? Self.args(command: command, shell: shell)
        v.processDelegate = check
        if dir != cwd { check?.finish(nil) }
        v.startProcess(executable: shell, args: args, environment: pairs, execName: name, currentDirectory: dir)
        return v
    }

    private func hubView(tabId: String, hub: any TerminalHub, cwd: String?, command: String?, processId: Int?, palette: Palette) -> TerminalView {
        let v = HubTerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        TermTheme.applyFont(size: fontSize, to: v)
        v.optionAsMetaKey = false
        apply(palette, to: v, id: tabId)
        v.requestedCwd = cwd
        v.onOutput = { [weak self, weak v] in
            guard let self, let v, self.views[tabId] === v else { return }
            self.problemScan.output(tabId, view: v)
        }
        v.onReady = { [weak self] in self?.onPaneReady?(tabId) }
        v.onMarks = { [weak self] in self?.onMarks?(tabId) }
        v.onWake = { [weak self] in self?.wake(tabId) }
        v.hasAgent = { [weak self] pid in self?.hasAgent?(pid) ?? false }
        v.onNotice = { [weak self] notice in self?.onNotice?(tabId, notice) }
        v.onAgentPaste = { [weak self] in self?.onAgentPaste?(tabId) }
        if onHistory != nil { v.onHistory = { [weak self] in self?.onHistory?(tabId) } }
        v.onCommands = { [weak self] entries in self?.forwardCommands(tabId, entries) }
        finishedSeen[tabId] = UInt64(Date().timeIntervalSince1970 * 1000)
        v.onFinished = { [weak self] commands in self?.forwardFinished(tabId, commands) }
        v.onOpenFile = { [weak self] path, line, col in self?.onOpenFile?(path, line, col) }
        v.findBarProvider = { [weak self] in MainActor.assumeIsolated { TermFindBar(theme: self?.theme) } }
        views[tabId] = v
        let session = processId != nil
        let dir = Self.directory(cwd)
        v.start(
            hub: hub,
            owner: {
                guard let pid = processId else { return nil }
                return await hub.ownerOf(pid)
            },
            plan: { [weak self] owner in self?.reopen.removeValue(forKey: tabId) ?? HubPlan.open(owner: owner, hasSession: session, cwd: dir, command: command) }
        )
        return v
    }

    private func forwardCommands(_ tabId: String, _ entries: [HubHistoryEntry]) {
        let seen = historySeen[tabId] ?? 0
        let fresh = entries.filter { $0.at > seen }
        guard let newest = fresh.map(\.at).max() else { return }
        historySeen[tabId] = newest
        onCommands?(tabId, fresh)
    }

    func forwardFinished(_ tabId: String, _ commands: [HubCommand]) {
        let seen = finishedSeen[tabId] ?? 0
        let fresh = commands.filter { $0.endedAt > seen }
        guard let newest = fresh.map(\.endedAt).max() else { return }
        finishedSeen[tabId] = newest
        onFinished?(tabId, fresh)
    }

    public var runningIds: [String] {
        views.compactMap { id, v in
            if let local = v as? LocalProcessTerminalView { return local.process.running ? id : nil }
            if let linked = v as? HubTerminalView { return linked.isLive && linked.spawned ? id : nil }
            return nil
        }
        .sorted()
    }

    public func isLiveHub(_ tabId: String) -> Bool {
        (views[tabId] as? HubTerminalView)?.isLive ?? false
    }

    public func isSpawned(_ tabId: String) -> Bool {
        guard let linked = views[tabId] as? HubTerminalView else { return false }
        return linked.spawned && linked.phase != .ended
    }

    public func paneId(_ tabId: String) -> String? {
        (views[tabId] as? HubTerminalView)?.paneId
    }

    public func marks(_ tabId: String) -> ShellMarks? {
        (views[tabId] as? HubTerminalView)?.marks
    }

    public func gridSize(_ tabId: String) -> (cols: Int, rows: Int)? {
        (views[tabId] as? HubTerminalView)?.grid
    }

    @discardableResult
    public func toggleBookmark(_ tabId: String, line: Int) -> HubBookmarkToggle? {
        (views[tabId] as? HubTerminalView)?.toggleBookmark(line: line)
    }

    public func isParked(_ tabId: String) -> Bool {
        deferred.contains(tabId) || ((views[tabId] as? HubTerminalView)?.parked ?? false)
    }

    public var deferredIds: Set<String> { deferred }

    public func deferSpawn(_ tabIds: Set<String>) {
        deferred.formUnion(tabIds.filter { views[$0] == nil })
    }

    @discardableResult
    func materialize(_ tabId: String) -> Bool {
        guard deferred.remove(tabId) != nil else { return false }
        woken.insert(tabId)
        Task { @MainActor [weak self] in self?.onWake?(tabId) }
        return true
    }

    public func setParked(_ tabId: String, _ parked: Bool) {
        (views[tabId] as? HubTerminalView)?.parked = parked
    }

    public func syncParked(_ parkedTabs: Set<String>, tabs: [String]) {
        let released = lastParked.subtracting(parkedTabs).intersection(deferred)
        lastParked = parkedTabs
        deferred.subtract(released)
        woken.formIntersection(parkedTabs)
        for id in tabs { setParked(id, parkedTabs.contains(id) && !woken.contains(id)) }
    }

    func wake(_ tabId: String) {
        woken.insert(tabId)
        setParked(tabId, false)
        onWake?(tabId)
    }

    public func showFind(_ tabId: String) {
        (views[tabId] as? HubTerminalView)?.showFind()
    }

    public func gutterCount(_ tabId: String) -> Int {
        (views[tabId] as? HubTerminalView)?.overlay.gutter.count ?? 0
    }

    @discardableResult
    public func paste(_ text: String, tabId: String) -> Bool {
        guard let v = views[tabId] else { return false }
        v.pasteText(Self.pasteKeepingGap(text))
        return true
    }

    public enum CommandInsert: Sendable, Equatable { case full, firstLine, notShell, busy, unavailable }

    public func insertCommand(_ text: String, tabId: String) -> CommandInsert {
        guard let v = views[tabId] as? HubTerminalView else { return .unavailable }
        let plan = Self.insertPlan(text, facts: v.commandFacts, bracketed: Self.bracketedMode(of: v))
        if let paste = plan.paste { v.pasteText(Self.pasteClean(paste)) }
        return plan.result
    }

    nonisolated static func insertPlan(_ text: String, facts: CommandFacts, bracketed: Bool) -> (result: CommandInsert, paste: String?) {
        switch CommandGate.insert(facts) {
        case .notShell: return (.notShell, nil)
        case .busy: return (.busy, nil)
        case .unavailable, .noIntegration: return (.unavailable, nil)
        case nil: break
        }
        let plan = CmdHistRules.insertion(text, bracketed: bracketed)
        guard !plan.text.isEmpty else { return (.unavailable, nil) }
        return (plan.firstLineOnly ? .firstLine : .full, plan.text)
    }

    static func bracketedMode(of view: TerminalView) -> Bool {
        view.terminalInputStateSnapshot()?.bracketedPasteMode ?? false
    }

    nonisolated static func pasteKeepingGap(_ text: String) -> String {
        let clean = pasteClean(text)
        return text.hasSuffix(" ") && !clean.isEmpty ? clean + " " : clean
    }

    nonisolated static func pasteClean(_ text: String) -> String {
        PasteText.clean(text)
    }

    public func tail(_ tabId: String, lines: Int = 6) -> [String] {
        guard let v = views[tabId] else { return [] }
        guard let snap = v.terminalContentSnapshot(region: .viewport) else { return [] }
        var out = snap.rows.map(\.text)
        while out.last?.isEmpty == true { out.removeLast() }
        return Array(out.suffix(lines))
    }

    public func close(_ tabId: String) {
        deferred.remove(tabId)
        woken.remove(tabId)
        reopen[tabId] = nil
        startup[tabId] = nil
        checks.removeValue(forKey: tabId)?.finish(nil)
        historySeen[tabId] = nil
        finishedSeen[tabId] = nil
        freqModels[tabId] = nil
        problemScan.close(tabId)
        guard let v = views.removeValue(forKey: tabId) else { return }
        applied[tabId] = nil
        if let local = v as? LocalProcessTerminalView { local.terminate() }
        if let linked = v as? HubTerminalView { linked.close() }
        v.removeFromSuperview()
    }

    @discardableResult
    public func restart(_ tabId: String, open: HubOpen) -> Bool {
        guard isSpawned(tabId) else { return false }
        close(tabId)
        reopen[tabId] = open
        return true
    }

    public func pendingReopen(_ tabId: String) -> HubOpen? { reopen[tabId] }

    public func closeAll() {
        for id in Array(views.keys) { close(id) }
    }

    public func retheme(_ palette: Palette) {
        for (id, v) in views { apply(palette, to: v, id: id) }
    }

    private func apply(_ p: Palette, to v: TerminalView, id: String) {
        guard applied[id] != p else { return }
        applied[id] = p
        TermTheme.apply(p, to: v)
    }

    public func runOnStart(_ tabId: String, script: String) {
        guard views[tabId] == nil else { return }
        startup[tabId] = script
    }

    func pendingStartup(_ tabId: String) -> String? { startup[tabId] }

    nonisolated static func startupArgs(script: String, shell: String) -> [String] {
        let quoted = "'" + shell.replacingOccurrences(of: "'", with: "'\\''") + "'"
        return ["-i", "-c", "\(script); exec \(quoted) -l"]
    }

    nonisolated static func args(command: String?, shell: String) -> [String] {
        guard let command, AgentCommand.isSafe(command) else { return [] }
        return startupArgs(script: command, shell: shell)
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
