import AppKit
import Synchronization
import UniformTypeIdentifiers
@preconcurrency import OrreryFFI
import FeatureNotify
import OrreryBridge

struct MacUiHooks: Sendable {
    let show: @MainActor @Sendable () -> Void
    let settings: @MainActor @Sendable () -> Void
    let quit: @MainActor @Sendable () -> Void
    var notice: @MainActor @Sendable (CoreNotice) -> Void = { _ in }
    var withdraw: @MainActor @Sendable (String) -> Void = { _ in }
    var tray: @MainActor @Sendable () -> Void = {}
    var toasts: @MainActor @Sendable ([CoreToast]) -> Void = { _ in }
}

enum MainHop {
    static func run<T: Sendable>(_ work: @MainActor () -> T) -> T {
        if Thread.isMainThread { return MainActor.assumeIsolated { work() } }
        return DispatchQueue.main.sync { MainActor.assumeIsolated { work() } }
    }

    static func post(_ work: @escaping @MainActor @Sendable () -> Void) {
        DispatchQueue.main.async { MainActor.assumeIsolated { work() } }
    }
}

final class MacUi: HostUiCallback {
    struct Flags: Sendable {
        var visible = false
        var focused = false
    }

    let hooks: MacUiHooks
    let flags = Mutex(Flags())

    init(hooks: MacUiHooks) {
        self.hooks = hooks
    }

    func setWindow(visible: Bool, focused: Bool) {
        flags.withLock { $0 = Flags(visible: visible, focused: focused) }
    }

    func emit(target: TargetDto, event: String, payloadJson: String) {
        guard event == CoreToasts.event else { return }
        let rows = CoreToasts.parse(payloadJson)
        MainHop.post { [hooks] in hooks.toasts(rows) }
    }
    func isUiThread() -> Bool { Thread.isMainThread }
    func hasMain() -> Bool { true }
    func mainVisible() -> Bool { flags.withLock { $0.visible } }
    func windowFocused() -> Bool { flags.withLock { $0.focused } }
    func showMain() { MainHop.post(hooks.show) }

    func confirm(req: ConfirmDto) -> UInt32? {
        MainHop.run { MacDialogs.confirm(req) }
    }

    func pick(req: PickDto) -> [String]? {
        MainHop.run { MacDialogs.pick(req) }
    }

    func saveAs(req: SaveAsDto) -> String? {
        MainHop.run { MacDialogs.saveAs(req) }
    }

    func notify(notice: NoticeDto) {
        let n = CoreNotice(tag: notice.tag, title: notice.title, body: notice.body, actions: notice.actions.map { (id: $0.id, label: $0.label) }, link: notice.link, silent: notice.silent)
        MainHop.post { [hooks] in hooks.notice(n) }
    }

    func withdraw(tag: String) {
        MainHop.post { [hooks] in hooks.withdraw(tag) }
    }

    func trayRefresh() {
        MainHop.post(hooks.tray)
    }
    func windowBackground(hex: String) {}
    func capture(what: CaptureDto) -> Data? { nil }
    func resource(rel: String) -> String? { nil }
    func loginItem(set: Bool?) -> Bool? {
        MainHop.run { set.map { LoginItem.set($0) } ?? LoginItem.get() }
    }
    func readPageStorage(deadlineMs: UInt64) -> String? { nil }

    func badge(count: UInt32, attention: Bool) {
        MainHop.post { NSApp.dockTile.badgeLabel = count > 0 ? String(count) : nil }
    }

    func attention(kind: AttentionDto) {
        guard kind != .stop else { return }
        let critical = kind == .critical
        MainHop.post { _ = NSApp.requestUserAttention(critical ? .criticalRequest : .informationalRequest) }
    }

    func clipboardText() -> String? {
        MainHop.run { NSPasteboard.general.string(forType: .string) }
    }

    func setClipboardText(text: String) -> Bool {
        MainHop.run {
            NSPasteboard.general.clearContents()
            return NSPasteboard.general.setString(text, forType: .string)
        }
    }

    func clipboardImagePng() -> Data? {
        MainHop.run {
            guard let image = NSImage(pasteboard: NSPasteboard.general), let tiff = image.tiffRepresentation else { return nil }
            return NSBitmapImageRep(data: tiff)?.representation(using: .png, properties: [:])
        }
    }

    func setClipboardImage(bytes: Data) -> Bool {
        MainHop.run {
            guard let image = NSImage(data: bytes) else { return false }
            NSPasteboard.general.clearContents()
            return NSPasteboard.general.writeObjects([image])
        }
    }

    func openUrl(url: String) -> Bool {
        guard let u = URL(string: url), let scheme = u.scheme?.lowercased(), ["http", "https", "mailto"].contains(scheme) else { return false }
        return MainHop.run { NSWorkspace.shared.open(u) }
    }

    func openPath(path: String) -> Bool {
        guard FileManager.default.fileExists(atPath: path) else { return false }
        return MainHop.run { NSWorkspace.shared.open(URL(fileURLWithPath: path)) }
    }

    func reveal(path: String) -> Bool {
        guard FileManager.default.fileExists(atPath: path) else { return false }
        MainHop.post { NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: path)]) }
        return true
    }

    func userDir(dir: UserDirDto) -> String? {
        MacDialogs.userDir(dir)
    }

    func quit(restart: Bool) {
        MainHop.post(hooks.quit)
    }

    func fontInstalled(family: String) -> Bool {
        MainHop.run { NSFontManager.shared.availableFontFamilies.contains(family) }
    }
}

final class MacEffects: UiEffectsCallback {
    let hooks: MacUiHooks

    init(hooks: MacUiHooks) {
        self.hooks = hooks
    }

    func focusWindow() { MainHop.post(hooks.show) }
    func revealPane(paneKey: String, focus: Bool) { MainHop.post(hooks.show) }
    func workspaceChanged(rev: UInt64) {}

    func openDialog(dialog: NativeDialogDto) {
        switch dialog {
        case .settings: MainHop.post(hooks.settings)
        case .about: MainHop.post { NSApp.orderFrontStandardAboutPanel(nil) }
        case .confirm(let req): MainHop.post { _ = MacDialogs.confirm(req) }
        }
    }
}
