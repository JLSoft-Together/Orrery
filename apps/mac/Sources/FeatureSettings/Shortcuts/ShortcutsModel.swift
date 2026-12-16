import Foundation
import Observation
import OrreryBridge
import OrreryUI

public struct ShortcutNotice: Equatable, Sendable {
    public var id: String
    public var text: String
}

@MainActor
@Observable
public final class ShortcutsModel {
    public private(set) var overrides: String?
    public var recording: String?
    public private(set) var notice: ShortcutNotice?
    @ObservationIgnored private let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        overrides = ShortcutsBridge.stored(defaults)
    }

    public var rows: [ShortcutRowDto] { ShortcutsBridge.rebindable(overrides) }
    public var groups: [ShortcutGroupDto] { ShortcutsBridge.groups(overrides) }
    public var anyChanged: Bool { overrides != nil }

    public static func name(_ id: String) -> String {
        let key = "keys.item.\(id)"
        let s = L.s(key)
        return s == key ? id : s
    }

    public func reload() {
        overrides = ShortcutsBridge.stored(defaults)
    }

    public func start(_ id: String) {
        recording = id
        notice = nil
    }

    public func stop() {
        recording = nil
    }

    @discardableResult
    public func apply(_ id: String, keys: [String]) -> Bool {
        let res = ShortcutsBridge.set(overrides, id: id, keys: keys)
        guard res.ok else {
            notice = ShortcutNotice(id: id, text: Self.reasonText(res))
            return false
        }
        notice = nil
        recording = nil
        commit(res.overridesJson)
        return true
    }

    public func capture(_ id: String, keyCode: UInt16, mods: ChordMods) {
        if keyCode == 53, mods.isEmpty || keyCode == 48 { stop(); notice = nil; return }
        if keyCode == 48, mods.isEmpty { stop(); return }
        guard let keys = ShortcutsBridge.chord(keyCode: keyCode, mods: mods) else { return }
        apply(id, keys: keys)
    }

    public func reset(_ id: String) {
        commit(ShortcutsBridge.reset(overrides, id: id))
        if notice?.id == id { notice = nil }
    }

    public func resetAll() {
        commit(ShortcutsBridge.reset(overrides, id: nil))
        notice = nil
    }

    private func commit(_ json: String?) {
        overrides = json
        ShortcutsBridge.save(json, defaults: defaults)
    }

    public static func reasonText(_ res: ShortcutSetDto) -> String {
        switch res.reason {
        case "conflict": L.f("shortcutsV109.reason.conflict", name(res.withId ?? ""))
        case let r?: L.s("shortcutsV109.reason.\(r)")
        case nil: ""
        }
    }
}
