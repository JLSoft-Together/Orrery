import Foundation
@preconcurrency import OrreryFFI

public typealias ReleaseDto = OrreryFFI.ReleaseDto
public typealias ChangeItemDto = OrreryFFI.ChangeItemDto
public typealias TipKeysDto = OrreryFFI.TipKeysDto

public enum ChangelogBridge {
    public static let seenKey = OrreryFFI.updateSeenKey()

    public static func releases() -> [ReleaseDto] { OrreryFFI.updateChangelog() }

    public static func shouldShow(seen: String?, current: String) -> Bool {
        OrreryFFI.updateShouldShowWhatsNew(seen: seen, current: current)
    }

    public static func isFresh(presentKeys: [String]) -> Bool { OrreryFFI.updateIsFreshInstall(presentKeys: presentKeys) }

    public static func compare(_ a: String, _ b: String) -> Double { OrreryFFI.updateCompareSemver(a: a, b: b) }
}

public final class TipsBridge: @unchecked Sendable {
    public static let storeKey = "ccm.tips"
    private let inner: TipsFfi

    public init(raw: String?) { inner = TipsFfi(raw: raw) }

    public func mouse(_ action: String, nowMs: Double) -> String? { inner.mouse(action: action, nowMs: nowMs) }
    public func key(_ action: String) { inner.key(action: action) }
    public func dismiss() { inner.dismiss() }
    public func setOff(_ off: Bool) { inner.setOff(off: off) }
    public var current: String? { inner.current() }
    public var stateJson: String { inner.stateJson() }
    public func keys(for action: String, overrides: String?) -> TipKeysDto? { inner.keysFor(action: action, overridesJson: overrides) }

    public static func isOff(_ raw: String?) -> Bool {
        guard let raw, let data = raw.data(using: .utf8), let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else { return false }
        return obj["off"] as? Bool == true
    }

    public static func withOff(_ raw: String?, off: Bool) -> String {
        let t = TipsBridge(raw: raw)
        t.setOff(off)
        return t.stateJson
    }
}
