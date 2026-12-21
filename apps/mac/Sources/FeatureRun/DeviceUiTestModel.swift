import Foundation
import Observation
import OrreryBridge

struct UiTestState: Equatable {
    var sdk: Int?
    var night: String?
    var fontScale: Double
    var densityPhysical: Double?
    var densityOverride: Double?
    var animationsOff: Bool
    var localeSupported: Bool
    var localeCurrent: String?
    var changed: [String]
}

enum UiChange: Equatable {
    case night(dark: Bool)
    case fontScale(Double)
    case animations(off: Bool)
    case density(Int?)
    case locale(pkg: String, tag: String)

    var json: JSONValue {
        switch self {
        case .night(let dark): .object(["key": .string("night"), "value": .string(dark ? "yes" : "no")])
        case .fontScale(let f): .object(["key": .string("fontScale"), "value": .number(f)])
        case .animations(let off): .object(["key": .string("animations"), "off": .bool(off)])
        case .density(let d): .object(["key": .string("density"), "value": d.map { .number(Double($0)) } ?? .null])
        case .locale(let pkg, let tag): .object(["key": .string("locale"), "pkg": .string(pkg), "value": .string(tag)])
        }
    }
}

@MainActor
@Observable
public final class DeviceUiTestModel {
    public static let fontScales: [Double] = [0.85, 1.0, 1.15, 1.3, 1.5]

    let id: String
    @ObservationIgnored let hub: ChannelHub
    @ObservationIgnored let defaults: UserDefaults
    @ObservationIgnored private var gen = 0
    var state: ToolLoad<UiTestState> = .idle
    public var pkg: String
    public private(set) var working = false
    public private(set) var actionError: String?
    public var confirmRestore = false
    public var densityText = ""
    public var localeText = ""

    public init(id: String, hub: ChannelHub, defaults: UserDefaults = .standard) {
        self.id = id
        self.hub = hub
        self.defaults = defaults
        pkg = PkgRule.remembered(defaults)
    }

    var pkgArg: JSONValue { PkgRule.isValid(pkg) ? .string(pkg) : .null }
    public var pkgValid: Bool { pkg.isEmpty || PkgRule.isValid(pkg) }

    public func load() async {
        gen += 1
        let g = gen
        state = .loading
        actionError = nil
        PkgRule.remember(pkg, defaults)
        let r = DeviceToolCall.outcome(await hub.call("ccm:dev-ui-read", [.string(id), pkgArg]))
        guard g == gen else { return }
        apply(r)
    }

    func set(_ change: UiChange) async {
        await write("ccm:dev-ui-set", [.string(id), change.json, pkgArg])
    }

    public func restoreAll() async {
        confirmRestore = false
        await write("ccm:dev-ui-restore", [.string(id), pkgArg])
    }

    private func write(_ channel: String, _ args: [JSONValue]) async {
        guard !working else { return }
        working = true
        actionError = nil
        gen += 1
        let g = gen
        let r = DeviceToolCall.outcome(await hub.call(channel, args))
        working = false
        guard g == gen else { return }
        switch r {
        case .failure(let f): actionError = f.text
        case .success: apply(r)
        }
    }

    private func apply(_ r: Result<JSONValue, ToolFail>) {
        switch r {
        case .failure(let f): state = .failed(f.text)
        case .success(let v): state = .ready(Self.parse(v["state"] ?? .null))
        }
    }

    static func parse(_ s: JSONValue) -> UiTestState {
        UiTestState(
            sdk: s.optNum("sdk").map(ToolInt.safe), night: s.opt("night"), fontScale: s.optNum("fontScale") ?? 1,
            densityPhysical: s["density"]?.optNum("physical"), densityOverride: s["density"]?.optNum("override"),
            animationsOff: s.flag("animationsOff"), localeSupported: s["locale"]?.flag("supported") ?? false,
            localeCurrent: s["locale"]?.opt("current"), changed: (s["changed"]?.array ?? []).compactMap(\.string)
        )
    }
}

enum UiInput {
    static let densityRange = 72...1000

    static func density(_ s: String) -> Int? {
        guard let n = Int(s.trimmingCharacters(in: .whitespaces)), densityRange.contains(n) else { return nil }
        return n
    }

    static func localeValid(_ s: String) -> Bool {
        let t = s.trimmingCharacters(in: .whitespaces)
        if t.isEmpty { return true }
        guard t.count <= 35 else { return false }
        let parts = t.split(separator: "-", omittingEmptySubsequences: false)
        guard let first = parts.first, (2...3).contains(first.count), first.allSatisfy({ $0.isASCII && $0.isLetter }) else { return false }
        return parts.dropFirst().allSatisfy { (2...8).contains($0.count) && $0.allSatisfy { $0.isASCII && ($0.isLetter || $0.isNumber) } }
    }
}

extension DeviceUiTestModel {
    var densityValue: Int? { UiInput.density(densityText) }
    var localeOk: Bool { UiInput.localeValid(localeText) }
    var canSetLocale: Bool { state.value?.localeSupported == true && pkgReady && localeOk }
    var pkgReady: Bool { PkgRule.isValid(pkg) }

    func applyDensity() async {
        guard let d = densityValue else { return }
        await set(.density(d))
    }

    func resetDensity() async {
        densityText = ""
        await set(.density(nil))
    }

    func applyLocale() async {
        guard canSetLocale else { return }
        await set(.locale(pkg: pkg, tag: localeText.trimmingCharacters(in: .whitespaces)))
    }
}
