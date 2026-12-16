import Foundation
import Observation
import OrreryBridge
import OrreryUI

@MainActor
@Observable
public final class TipsModel {
    public private(set) var current: String?
    @ObservationIgnored private var bridge: TipsBridge
    @ObservationIgnored private let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        bridge = TipsBridge(raw: defaults.string(forKey: TipsBridge.storeKey))
    }

    public var off: Bool { TipsBridge.isOff(bridge.stateJson) }

    public var text: String? {
        guard let a = current, let k = bridge.keys(for: a, overrides: ShortcutsBridge.stored(defaults)) else { return nil }
        if a == "tab" { return L.f("tips.tab", k.keys, k.cycle ?? "") }
        return L.f("tips.\(a)", k.keys)
    }

    private func syncOff() {
        let stored = TipsBridge.isOff(defaults.string(forKey: TipsBridge.storeKey))
        if stored != off { bridge.setOff(stored) }
    }

    public func mouse(_ action: String, now: Date = Date()) {
        syncOff()
        current = bridge.mouse(action, nowMs: now.timeIntervalSince1970 * 1000)
        persist()
    }

    public func key(_ action: String) {
        syncOff()
        bridge.key(action)
        current = bridge.current
        persist()
    }

    public func dismiss() {
        bridge.dismiss()
        current = nil
    }

    public func setOff(_ value: Bool) {
        bridge.setOff(value)
        current = bridge.current
        persist()
    }

    public func reload() {
        bridge = TipsBridge(raw: defaults.string(forKey: TipsBridge.storeKey))
        current = nil
    }

    private func persist() {
        defaults.set(bridge.stateJson, forKey: TipsBridge.storeKey)
    }
}
