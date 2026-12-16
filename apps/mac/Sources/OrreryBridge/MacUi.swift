import AppKit
import ServiceManagement
import Synchronization
@preconcurrency import OrreryFFI

public struct MacUiHooks: Sendable {
    public var show: @MainActor @Sendable () -> Void
    public var settings: @MainActor @Sendable () -> Void
    public var quit: @MainActor @Sendable () -> Void
    public var notice: @MainActor @Sendable (NoticeDto) -> Void = { _ in }
    public var withdraw: @MainActor @Sendable (String) -> Void = { _ in }
    public var tray: @MainActor @Sendable () -> Void = {}
    public var toasts: @MainActor @Sendable ([CoreToast]) -> Void = { _ in }
    public var badge: @MainActor @Sendable (UInt32, Bool) -> Void = { count, _ in
        NSApp.dockTile.badgeLabel = count > 0 ? String(count) : nil
    }
    public var attention: @MainActor @Sendable (AttentionDto) -> Void = { kind in
        guard kind != .stop else { return }
        _ = NSApp.requestUserAttention(kind == .critical ? .criticalRequest : .informationalRequest)
    }
    public var background: @MainActor @Sendable (String) -> Void = { _ in }
    public var confirm: @MainActor @Sendable (ConfirmDto) -> UInt32? = { MacDialogs.confirm($0) }
    public var pick: @MainActor @Sendable (PickDto) -> [String]? = { MacDialogs.pick($0) }
    public var saveAs: @MainActor @Sendable (SaveAsDto) -> String? = { MacDialogs.saveAs($0) }
    public var about: @MainActor @Sendable () -> Void = { NSApp.orderFrontStandardAboutPanel(nil) }
    public var revealPane: @MainActor @Sendable (String, Bool) -> Void = { _, _ in }
    public var workspaceChanged: @MainActor @Sendable (UInt64) -> Void = { _ in }

    public init(
        show: @escaping @MainActor @Sendable () -> Void,
        settings: @escaping @MainActor @Sendable () -> Void,
        quit: @escaping @MainActor @Sendable () -> Void
    ) {
        self.show = show
        self.settings = settings
        self.quit = quit
    }
}

public enum MainHop {
    public static func run<T: Sendable>(_ work: @MainActor () -> T) -> T {
        if Thread.isMainThread { return MainActor.assumeIsolated { work() } }
        return DispatchQueue.main.sync { MainActor.assumeIsolated { work() } }
    }

    public static func post(_ work: @escaping @MainActor @Sendable () -> Void) {
        DispatchQueue.main.async { MainActor.assumeIsolated { work() } }
    }
}

public enum LoginItem {
    public static func get() -> Bool? {
        guard Bundle.main.bundleIdentifier != nil else { return nil }
        return SMAppService.mainApp.status == .enabled
    }

    public static func set(_ on: Bool) -> Bool? {
        guard Bundle.main.bundleIdentifier != nil else { return nil }
        do {
            if on { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() }
        } catch {
            CoreLog.line("warn", "login item change failed")
        }
        return get()
    }
}

public final class MacUi: HostUiCallback {
    struct Flags: Sendable {
        var visible = false
        var focused = false
    }

    let hooks: MacUiHooks
    nonisolated(unsafe) let pasteboard: NSPasteboard
    let flags = Mutex(Flags())

    public init(hooks: MacUiHooks, pasteboard: NSPasteboard = .general) {
        self.hooks = hooks
        self.pasteboard = pasteboard
    }

    public func setWindow(visible: Bool, focused: Bool) {
        flags.withLock { $0 = Flags(visible: visible, focused: focused) }
    }

    public func emit(target: TargetDto, event: String, payloadJson: String) {
        guard event == CoreToasts.event else { return }
        let rows = CoreToasts.parse(payloadJson)
        MainHop.post { [hooks] in hooks.toasts(rows) }
    }
    public func isUiThread() -> Bool { Thread.isMainThread }
    public func hasMain() -> Bool { true }
    public func mainVisible() -> Bool { flags.withLock { $0.visible } }
    public func windowFocused() -> Bool { flags.withLock { $0.focused } }
    public func showMain() { MainHop.post(hooks.show) }

    public func confirm(req: ConfirmDto) -> UInt32? {
        MainHop.run { [hooks] in hooks.confirm(req) }
    }

    public func pick(req: PickDto) -> [String]? {
        MainHop.run { [hooks] in hooks.pick(req) }
    }

    public func saveAs(req: SaveAsDto) -> String? {
        MainHop.run { [hooks] in hooks.saveAs(req) }
    }

    public func notify(notice: NoticeDto) {
        MainHop.post { [hooks] in hooks.notice(notice) }
    }

    public func withdraw(tag: String) {
        MainHop.post { [hooks] in hooks.withdraw(tag) }
    }

    public func trayRefresh() {
        MainHop.post(hooks.tray)
    }

    public func windowBackground(hex: String) {
        MainHop.post { [hooks] in hooks.background(hex) }
    }

    public func capture(what: CaptureDto) -> Data? { nil }

    public func resource(rel: String) -> String? {
        guard !rel.isEmpty, !rel.contains(".."), let base = Bundle.main.resourceURL else { return nil }
        let url = base.appendingPathComponent(rel)
        return FileManager.default.fileExists(atPath: url.path) ? url.path : nil
    }

    public func loginItem(set: Bool?) -> Bool? {
        MainHop.run { set.map { LoginItem.set($0) } ?? LoginItem.get() }
    }

    public func readPageStorage(deadlineMs: UInt64) -> String? { nil }

    public func badge(count: UInt32, attention: Bool) {
        MainHop.post { [hooks] in hooks.badge(count, attention) }
    }

    public func attention(kind: AttentionDto) {
        MainHop.post { [hooks] in hooks.attention(kind) }
    }

    public func clipboardText() -> String? {
        MainHop.run { [pasteboard] in pasteboard.string(forType: .string) }
    }

    public func setClipboardText(text: String) -> Bool {
        MainHop.run { [pasteboard] in
            pasteboard.clearContents()
            return pasteboard.setString(text, forType: .string)
        }
    }

    public func clipboardImagePng() -> Data? {
        MainHop.run { [pasteboard] in
            guard let image = NSImage(pasteboard: pasteboard), let tiff = image.tiffRepresentation else { return nil }
            return NSBitmapImageRep(data: tiff)?.representation(using: .png, properties: [:])
        }
    }

    public func setClipboardImage(bytes: Data) -> Bool {
        MainHop.run { [pasteboard] in
            guard let image = NSImage(data: bytes) else { return false }
            pasteboard.clearContents()
            return pasteboard.writeObjects([image])
        }
    }

    public func openUrl(url: String) -> Bool {
        guard let u = URL(string: url), let scheme = u.scheme?.lowercased(), ["http", "https", "mailto"].contains(scheme) else { return false }
        return MainHop.run { NSWorkspace.shared.open(u) }
    }

    public func openPath(path: String) -> Bool {
        guard FileManager.default.fileExists(atPath: path) else { return false }
        return MainHop.run { NSWorkspace.shared.open(URL(fileURLWithPath: path)) }
    }

    public func reveal(path: String) -> Bool {
        guard FileManager.default.fileExists(atPath: path) else { return false }
        MainHop.post { NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: path)]) }
        return true
    }

    public func userDir(dir: UserDirDto) -> String? {
        MacDialogs.userDir(dir)
    }

    public func quit(restart: Bool) {
        MainHop.post(hooks.quit)
    }

    public func fontInstalled(family: String) -> Bool {
        MainHop.run { NSFontManager.shared.availableFontFamilies.contains(family) }
    }
}
