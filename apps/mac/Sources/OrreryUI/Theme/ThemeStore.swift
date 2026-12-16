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
    public private(set) var osReducedMotion: Bool
    public private(set) var palette: Palette
    public private(set) var tokens: TokensDto
    @ObservationIgnored private let defaults: UserDefaults

    public var motion: MotionMode {
        MotionBridge.effective(stored: motionPref?.rawValue, osReduced: osReducedMotion)
    }

    public var starsOn: Bool {
        ThemeCatalog.variant(id.rawValue)?.stars ?? false
    }

    public func setOsReducedMotion(_ value: Bool) {
        if osReducedMotion != value { osReducedMotion = value }
    }

    public init(defaults: UserDefaults = .standard, override: String? = nil, osReducedMotion: Bool = NSWorkspace.shared.accessibilityDisplayShouldReduceMotion) {
        self.defaults = defaults
        self.osReducedMotion = osReducedMotion
        motionPref = defaults.string(forKey: Self.motionKey).flatMap(MotionMode.init(rawValue:))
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
        environment(store).environment(\.tokens, store.tokens)
    }
}
