import Foundation
import SwiftUI
import Observation
import OrreryBridge
import OrreryUI

public enum SettingsPrefs {
    public static let clashToast = "ccm.mac.clashToast.v1"
    public static let queueAutoFill = "ccm.mac.queueAutoFill.v1"
    public static let page = "ccm.settings.page"
    public static let forceWeb = "ccm.native.forceWeb"
}

public struct AboutInfo: Sendable, Equatable {
    public var version: String
    public var build: String
    public var system: String

    public static func current(_ bundle: Bundle = .main) -> AboutInfo {
        let v = bundle.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "dev"
        let b = bundle.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? "0"
        let os = ProcessInfo.processInfo.operatingSystemVersion
        return AboutInfo(version: v, build: b, system: "macOS \(os.majorVersion).\(os.minorVersion).\(os.patchVersion)")
    }
}

@MainActor
final class ClipboardDoor {
    var read: () -> String? = { nil }
}

struct HitsKey: Equatable {
    let query: String
    let language: AppLanguage
    let env: SettingsEnv
}

@MainActor
@Observable
public final class SettingsModel {
    public nonisolated static let fontRange = 10...22
    public static let defaultFontSize = Prefs.terminalFontSizeDefault
    public static let flashSeconds = SettingsGate.flashSeconds

    public let theme: ThemeStore
    public var page: SettingsPage {
        didSet {
            guard page != oldValue else { return }
            tab = page.firstTab
            leaveSetup(oldValue)
            enterSetup(page)
            defaults.set(page.rawValue, forKey: SettingsPrefs.page)
        }
    }
    public private(set) var tab = ""
    public var env: SettingsEnv
    public private(set) var forceWeb: [String]
    public var query = ""
    public private(set) var advancedOpen: Set<SettingsPage> = []
    public private(set) var flash: String?
    public let channels: SettingsChannelStore
    public let accounts: AccountsModel
    public let github: GitHubModel
    public let telegram: TelegramModel
    public let remote: RemoteModel
    public let pairSheet: PairSheetModel
    public let teleSheet: TeleSheetModel
    public let restore = RestoreModel()
    public let bug = BugReportModel()
    public let access: FileAccessModel
    public let bridge: BridgeSetupModel
    @ObservationIgnored public var doors = SetupDoors()
    public let prefs: SettingsPrefStore
    public let notifyLevels: NotifyLevelStore
    public let update = UpdateModel()
    public let shortcuts: ShortcutsModel
    public let appearance: AppearancePrefs
    public let tips: TipsModel
    public var dialog: SettingsDialog?
    @ObservationIgnored private let clipboardDoor: ClipboardDoor
    @ObservationIgnored var remoteLeaveDeferred = false
    public let whatsNew: WhatsNewModel
    public let about = AboutInfo.current()
    public private(set) var loginState: Bool?
    public var language: AppLanguage {
        didSet {
            guard language != oldValue else { return }
            defaults.set(language.rawValue, forKey: Prefs.language)
            L.language = language
            onLanguage?()
        }
    }
    public var terminalFontSize: Int {
        didSet {
            guard terminalFontSize != oldValue, Self.fontRange.contains(terminalFontSize) else { return }
            defaults.set(terminalFontSize, forKey: Prefs.terminalFontSize)
            onFontSize?(terminalFontSize)
        }
    }
    public var defaultAgent: LaunchAgent {
        didSet { defaults.set(defaultAgent.rawValue, forKey: Prefs.launchAgent) }
    }
    public var notifications: Bool {
        didSet {
            defaults.set(notifications, forKey: Prefs.notifications)
            prefs.touch()
        }
    }
    public var notificationsBlocked = false
    public var clashToast: Bool {
        didSet {
            defaults.set(clashToast, forKey: SettingsPrefs.clashToast)
            prefs.touch()
        }
    }
    public var queueAutoFill: Bool {
        didSet { defaults.set(queueAutoFill, forKey: SettingsPrefs.queueAutoFill) }
    }
    @ObservationIgnored public var hub: ChannelHub? {
        didSet {
            channels.hub = hub
            update.hub = hub
            attachSetup(hub)
        }
    }
    @ObservationIgnored public var loginItem: (get: () -> Bool?, set: (Bool) -> Bool?)?
    @ObservationIgnored public var onNotifyTest: (() -> Bool)?
    @ObservationIgnored public var onLanguage: (() -> Void)?
    @ObservationIgnored public var devicesPanel: (() -> AnyView)?
    @ObservationIgnored public var onFontSize: ((Int) -> Void)?
    @ObservationIgnored let defaults: UserDefaults
    @ObservationIgnored private var hitsMemo: (key: HitsKey, hits: [SettingsEntry])?
    @ObservationIgnored private var flashTask: Task<Void, Never>?

    public init(theme: ThemeStore, env: SettingsEnv = .mac, defaults: UserDefaults = .standard) {
        self.theme = theme
        self.env = env
        self.defaults = defaults
        let store = SettingsChannelStore()
        channels = store
        accounts = AccountsModel(store: store)
        github = GitHubModel(store: store)
        telegram = TelegramModel(store: store)
        remote = RemoteModel(store: store)
        pairSheet = PairSheetModel(remote: remote)
        let clip = ClipboardDoor()
        teleSheet = TeleSheetModel(telegram: telegram, store: store, readClipboard: { clip.read() })
        clipboardDoor = clip
        access = FileAccessModel(store: store)
        bridge = BridgeSetupModel(store: store)
        prefs = SettingsPrefStore(defaults: defaults)
        notifyLevels = NotifyLevelStore(defaults: defaults)
        shortcuts = ShortcutsModel(defaults: defaults)
        appearance = AppearancePrefs(defaults: defaults)
        appearance.onLook = { [weak theme] d, c, s in theme?.applyLook(density: d, clearTerm: c, starsPanels: s) }
        tips = TipsModel(defaults: defaults)
        whatsNew = WhatsNewModel(version: AboutInfo.current().version, defaults: defaults)
        let saved = SettingsGate.load(defaults.string(forKey: SettingsPrefs.page), env)
        page = saved
        tab = saved.firstTab
        forceWeb = NativeRoutes.sanitize(defaults.stringArray(forKey: SettingsPrefs.forceWeb) ?? [])
        language = Self.savedLanguage(defaults)
        terminalFontSize = Self.savedFontSize(defaults)
        defaultAgent = defaults.string(forKey: Prefs.launchAgent).flatMap(LaunchAgent.init(rawValue:)) ?? .claude
        notifications = defaults.object(forKey: Prefs.notifications) as? Bool ?? true
        clashToast = defaults.object(forKey: SettingsPrefs.clashToast) as? Bool ?? true
        queueAutoFill = defaults.object(forKey: SettingsPrefs.queueAutoFill) as? Bool ?? true
        restore.applyLocal = { [weak self] local in
            let count = PagePrefs.apply(local, to: defaults)
            self?.prefs.touch()
            return count
        }
        wireSetup()
        clipboardDoor.read = { [weak self] in self?.doors.readClipboard() }
    }

    public var hits: [SettingsEntry] {
        let key = HitsKey(query: trimmedQuery, language: language, env: env)
        if let memo = hitsMemo, memo.key == key { return memo.hits }
        let value = SettingsGate.hits(SettingsRegistry.search(key.query) { L.s($0) }, env)
        hitsMemo = (key, value)
        return value
    }

    public var trimmedQuery: String {
        query.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    public var hitCounts: [SettingsPage: Int] {
        Dictionary(grouping: hits, by: \.page).mapValues(\.count)
    }

    public func lock(_ gate: SettingsGateKind) -> SettingsPageLock? {
        SettingsGate.lock(gate, env)
    }

    public func isAdvancedOpen(_ p: SettingsPage) -> Bool {
        advancedOpen.contains(p)
    }

    public func toggleAdvanced(_ p: SettingsPage) {
        if advancedOpen.contains(p) { advancedOpen.remove(p) } else { advancedOpen.insert(p) }
    }

    @discardableResult
    public func navigate(to raw: String) -> Bool {
        if let e = SettingsRegistry.entry(raw), SettingsGate.open(e.gate, env) {
            jump(e)
            return true
        }
        guard let p = SettingsPage.parse(raw) else { return false }
        select(p)
        return true
    }

    public func setTab(_ id: String) {
        guard page.tabs.contains(where: { $0.id == id }) else { return }
        tab = id
    }

    public var pageLock: SettingsPageLock? {
        page.gate.flatMap { lock($0) }
    }

    public func tabCount(_ id: String) -> Int? {
        let n: Int
        switch (page, id) {
        case (.remote, "phones"): n = remote.phones.count
        case (.telegram, "routes"): n = telegram.current.routes.count
        case (.telegram, "templates"): n = telegram.current.templates?.count ?? 0
        default: return nil
        }
        return n > 0 ? n : nil
    }

    public func jumpFirst() {
        guard let first = hits.first else { return }
        jump(first)
    }

    public func setForceWeb(_ route: String, on: Bool) {
        forceWeb = NativeRoutes.set(forceWeb, route: route, on: on)
        defaults.set(forceWeb, forKey: SettingsPrefs.forceWeb)
    }

    public func select(_ p: SettingsPage) {
        page = p
        query = ""
    }

    public func jump(_ e: SettingsEntry) {
        query = ""
        page = e.page
        tab = e.page.tab(of: e.id)
        if e.advanced { advancedOpen.insert(e.page) }
        flash = e.id
        flashTask?.cancel()
        flashTask = KitTimer.delayed(.seconds(Self.flashSeconds)) { [weak self] in
            self?.flash = nil
        }
    }

    public func refreshPage() async {
        loginState = loginItem?.get()
        await channels.refresh(page, env: env)
        if page == .about { await update.refresh() }
    }

    public func setLogin(_ on: Bool) async {
        if let loginItem {
            loginState = loginItem.set(on)
        } else {
            await channels.act("ccm:login-item", [.bool(on)], then: .store("ccm:login-item"))
        }
    }

    public func reload() {
        loginState = loginItem?.get()
        let agent = defaults.string(forKey: Prefs.launchAgent).flatMap(LaunchAgent.init(rawValue:)) ?? .claude
        if agent != defaultAgent { defaultAgent = agent }
    }

    public static func savedLanguage(_ defaults: UserDefaults) -> AppLanguage {
        defaults.string(forKey: Prefs.language).flatMap(AppLanguage.init(rawValue:)) ?? .system
    }

    public static func savedFontSize(_ defaults: UserDefaults) -> Int {
        let v = defaults.integer(forKey: Prefs.terminalFontSize)
        return fontRange.contains(v) ? v : defaultFontSize
    }
}

public extension SettingsModel {
    func startLogin(_ on: Bool) {
        Task { await setLogin(on) }
    }
}
