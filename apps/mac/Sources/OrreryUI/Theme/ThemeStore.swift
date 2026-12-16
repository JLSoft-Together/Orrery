import SwiftUI
import AppKit
import Observation
import OrreryBridge

@MainActor
@Observable
public final class ThemeStore {
    public static let prefKey = "ccm.mac.theme"
    public static let customKey = "ccm.next.custom"
    public static let randomKey = "ccm.next.randomPalette"
    public static let motionKey = "ccm.next.motion"
    public static let uiFontKey = "ccm.font.ui"
    public static let codeFontKey = "ccm.font.code"
    public static let zoomKey = UIZoom.prefKey

    public var id: ThemeId {
        didSet {
            refresh()
            defaults.set(id.rawValue, forKey: Self.prefKey)
        }
    }
    public var customJson: String? {
        didSet {
            defaults.set(customJson, forKey: Self.customKey)
            refresh()
        }
    }
    public var randomJson: String? {
        didSet {
            defaults.set(randomJson, forKey: Self.randomKey)
            refresh()
        }
    }
    public var motionPref: MotionMode? {
        didSet { defaults.set(motionPref?.rawValue, forKey: Self.motionKey) }
    }
    public var uiFontId: String {
        didSet {
            guard uiFontId != oldValue else { return }
            defaults.set(uiFontId, forKey: Self.uiFontKey)
            syncType()
        }
    }
    public var codeFontId: String {
        didSet {
            guard codeFontId != oldValue else { return }
            defaults.set(codeFontId, forKey: Self.codeFontKey)
            syncType()
            onCodeFont?()
        }
    }
    public private(set) var zoom: Double
    @ObservationIgnored public var onCodeFont: (() -> Void)?
    public private(set) var typeRevision = 0
    public private(set) var osReducedMotion: Bool
    public private(set) var palette: Palette
    public private(set) var shape: ThemeShape
    public private(set) var chrome: ElevationChrome
    public private(set) var pane: PaneChrome
    public private(set) var tokens: TokensDto
    @ObservationIgnored private let defaults: UserDefaults
    @ObservationIgnored private let zoomStore: (any ZoomStore)?

    public var motion: MotionMode {
        MotionBridge.effective(stored: motionPref?.rawValue, osReduced: osReducedMotion)
    }

    public var starsOn: Bool {
        ThemeCatalog.variant(id.rawValue)?.stars ?? false
    }

    public var scale: Double { UIZoom.factor(zoom) }

    public var zoomPercent: Int { UIZoom.percent(zoom) }

    @discardableResult
    public func applyZoom(_ action: UIZoom.Action) -> Int {
        let next = UIZoom.next(zoom, action)
        if next != zoom {
            zoom = next
            if let zoomStore { zoomStore.save(next) } else { defaults.set(next, forKey: Self.zoomKey) }
            syncType()
        }
        return zoomPercent
    }

    private func syncType() {
        Fonts.selection = FontSelection(ui: uiFontId, code: codeFontId, scale: scale)
        typeRevision += 1
    }

    public func setOsReducedMotion(_ value: Bool) {
        if osReducedMotion != value { osReducedMotion = value }
    }

    public init(defaults: UserDefaults = .standard, override: String? = nil, osReducedMotion: Bool = NSWorkspace.shared.accessibilityDisplayShouldReduceMotion, zoomStore: (any ZoomStore)? = nil) {
        self.defaults = defaults
        self.zoomStore = zoomStore
        self.osReducedMotion = osReducedMotion
        motionPref = defaults.string(forKey: Self.motionKey).flatMap(MotionMode.init(rawValue:))
        let ui = defaults.string(forKey: Self.uiFontKey)
        let code = defaults.string(forKey: Self.codeFontKey)
        let uiId = ui.flatMap { Fonts.isValid(.ui, $0) ? $0 : nil } ?? FontSelection.systemId
        let codeId = code.flatMap { Fonts.isValid(.code, $0) ? $0 : nil } ?? FontSelection.systemId
        let level = zoomStore.map { ZoomMigration.resolve(store: $0, defaults: defaults) } ?? UIZoom.clamp(defaults.double(forKey: Self.zoomKey))
        uiFontId = uiId
        codeFontId = codeId
        zoom = level
        Fonts.selection = FontSelection(ui: uiId, code: codeId, scale: UIZoom.factor(level))
        let saved = override ?? defaults.string(forKey: Self.prefKey)
        let initial = saved.flatMap(ThemeId.init(resolving:)) ?? .orreryDark
        let custom = defaults.string(forKey: Self.customKey)
        let random = defaults.string(forKey: Self.randomKey)
        id = initial
        customJson = custom
        randomJson = random
        let made = Self.build(initial, custom: custom, random: random)
        tokens = made.0
        palette = made.1
        shape = ThemeCatalog.shape(for: initial)
        chrome = ElevationChrome.resolve(initial, custom: custom, random: random)
        pane = PaneChrome.resolve(initial)
    }

    private static func build(_ id: ThemeId, custom: String?, random: String?) -> (TokensDto, Palette) {
        let generated = id.variant.kind == "generated"
        guard generated, custom != nil || random != nil else { return ThemeCatalog.entry(id) }
        let tokens = ThemeCatalog.resolve(id, custom: custom, random: random)
        return (tokens, Palette(id: id, tokens: tokens))
    }

    private func refresh() {
        let made = Self.build(id, custom: customJson, random: randomJson)
        tokens = made.0
        palette = made.1
        shape = ThemeCatalog.shape(for: id)
        chrome = ElevationChrome.resolve(id, custom: customJson, random: randomJson)
        pane = PaneChrome.resolve(id)
    }

    public func cycle() {
        let all = ThemeId.allCases
        let i = all.firstIndex(of: id) ?? 0
        id = all[(i + 1) % all.count]
    }
}

private struct TokensKey: EnvironmentKey {
    static let defaultValue: TokensDto = ThemeCatalog.tokens(for: .orreryDark)
}

extension EnvironmentValues {
    public var tokens: TokensDto {
        get { self[TokensKey.self] }
        set { self[TokensKey.self] = newValue }
    }
}

extension View {
    @MainActor
    public func themed(_ store: ThemeStore) -> some View {
        environment(store).environment(\.tokens, store.tokens).environment(\.shape, store.shape).environment(\.elevationChrome, store.chrome).environment(\.paneChrome, store.pane).environment(\.uiScale, CGFloat(store.scale))
    }

    func typeTracked() -> some View { modifier(TypeTrack()) }
}

struct TypeTrack: ViewModifier {
    @Environment(ThemeStore.self) private var theme

    func body(content: Content) -> some View {
        _ = theme.typeRevision
        return content
    }
}
