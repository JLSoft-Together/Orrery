import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class SettingsPrefStore {
    @ObservationIgnored private let defaults: UserDefaults
    private var revision = 0
    @ObservationIgnored private var corePort: (any AppFlagsPort)?
    @ObservationIgnored private var coreSent: [String: Bool]?

    @ObservationIgnored public var onNotifyChange: (() -> Void)?
    @ObservationIgnored private var notifySent: NotifyPatch?

    public static let coreFlagIDs = ["notifyEnable", "break", "clickMenu", "menuToast", "bugReportNudge", "secretGuard", "shell", "compactAuto", "notifyStuck", "notifyLoop", "notifyContext", "notifyLimit", "notifyWaiting", "notifyDone", "agentShim"]

    public nonisolated static let legacyKeys: [String: String] = [
        "notifyEnable": Prefs.notifications,
        "clash": SettingsPrefs.clashToast,
    ]

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        migrateTips()
        sanitize()
    }

    public func touch() {
        revision &+= 1
        pushCore()
        onNotifyChange?()
    }

    public var notifyPatch: NotifyPatch {
        var patch = NotifyPatch()
        if isStored("toast") { patch.toast = flag("toast") }
        for row in PrefDefs.notifyKinds where isStored(row.toast) { patch.kinds[row.kind] = flag(row.toast) }
        if ["quiet", "quietFrom", "quietTo"].contains(where: isStored) {
            patch.quiet = NotifyQuiet(enabled: flag("quiet"), from: time("quietFrom"), to: time("quietTo"))
        }
        if isStored("stuck") { patch.stuckMinutes = count("stuck") }
        if isStored("idle") { patch.idleMinutes = count("idle") }
        return patch
    }

    public func takeNotifyPatch() -> NotifyPatch? {
        let patch = notifyPatch
        guard !patch.isEmpty, patch != notifySent else { return nil }
        notifySent = patch
        return patch
    }

    public func forgetNotifySent() {
        notifySent = nil
    }

    public func mirrorNotify(_ value: JSONValue) {
        let hook = onNotifyChange
        onNotifyChange = nil
        defer {
            onNotifyChange = hook
            notifySent = notifyPatch
        }
        if let toast = value["toast"]?.string, toast == "on" || toast == "off" { setFlag("toast", toast == "on") }
        for row in PrefDefs.notifyKinds {
            if let on = value["kinds"]?[row.kind]?.decode(Bool.self) { setFlag(row.toast, on) }
        }
        if let on = value["quiet"]?["enabled"]?.decode(Bool.self) { setFlag("quiet", on) }
        if let from = value["quiet"]?["from"]?.string { setTime("quietFrom", from) }
        if let to = value["quiet"]?["to"]?.string { setTime("quietTo", to) }
        for (id, key) in [("stuck", "stuckMinutes"), ("idle", "idleMinutes")] {
            if let n = value[key]?.decode(Int.self) { setCount(id, n) }
        }
    }

    public func allowsInApp(_ kind: String) -> Bool {
        switch kind {
        case "waiting", "security": flag("notifyWaiting")
        case "done": flag("notifyDone")
        default: true
        }
    }

    public func chimes(at now: Date = Date(), calendar: Calendar = .current) -> Bool {
        flag("sound") && !isQuiet(at: now, calendar: calendar)
    }

    public func isQuiet(at now: Date = Date(), calendar: Calendar = .current) -> Bool {
        guard flag("quiet") else { return false }
        let parts = calendar.dateComponents([.hour, .minute], from: now)
        let t = String(format: "%02d:%02d", parts.hour ?? 0, parts.minute ?? 0)
        let from = time("quietFrom"), to = time("quietTo")
        return from <= to ? t >= from && t < to : t >= from || t < to
    }

    private func isStored(_ id: String) -> Bool { rawStored(id) != nil }

    public var coreFlags: [String: Bool] {
        Dictionary(uniqueKeysWithValues: Self.coreFlagIDs.compactMap { id in PrefDefs.def(id).map { ($0.key, flag(id)) } })
    }

    public func attachCore(_ port: any AppFlagsPort) {
        corePort = port
        coreSent = nil
        pushCore()
    }

    private func pushCore() {
        guard let corePort else { return }
        let flags = coreFlags
        guard flags != coreSent else { return }
        coreSent = flags
        corePort.save(flags)
    }

    public func storageKey(_ id: String) -> String {
        Self.legacyKeys[id] ?? PrefDefs.def(id)?.key ?? id
    }

    private static let tipsID = "tips"
    private static let legacyTipsKey = "ccm.tips.enabled"

    private func migrateTips() {
        guard let old = defaults.object(forKey: Self.legacyTipsKey) else { return }
        let on = (old as? Bool) ?? ((old as? String) != "0")
        let key = storageKey(Self.tipsID)
        defaults.set(TipsBridge.withOff(defaults.string(forKey: key), off: !on), forKey: key)
        defaults.removeObject(forKey: Self.legacyTipsKey)
    }

    private func raw(_ id: String) -> String? {
        _ = revision
        if id == Self.tipsID { return TipsBridge.isOff(defaults.string(forKey: storageKey(id))) ? "0" : "1" }
        let obj = defaults.object(forKey: storageKey(id))
        if let b = obj as? Bool { return b ? "1" : "0" }
        return obj as? String
    }

    private func write(_ id: String, _ value: String) {
        let key = storageKey(id)
        if id == Self.tipsID {
            defaults.set(TipsBridge.withOff(defaults.string(forKey: key), off: value == "0"), forKey: key)
        } else if Self.legacyKeys[id] != nil {
            defaults.set(value == "1", forKey: key)
        } else {
            defaults.set(value, forKey: key)
        }
        revision &+= 1
        pushCore()
        onNotifyChange?()
    }

    public func sanitize() {
        for d in PrefDefs.all {
            guard let r = rawStored(d.id), !PrefDefs.valid(d.kind, r) else { continue }
            defaults.removeObject(forKey: storageKey(d.id))
        }
        revision &+= 1
    }

    private func rawStored(_ id: String) -> String? {
        if id == Self.tipsID { return nil }
        let obj = defaults.object(forKey: storageKey(id))
        if let b = obj as? Bool { return b ? "1" : "0" }
        if let s = obj as? String { return s }
        return obj == nil ? nil : "?"
    }

    public func flag(_ id: String) -> Bool {
        guard let d = PrefDefs.def(id), case .flag(let fallback) = d.kind else { return false }
        switch raw(id) {
        case "1": return true
        case "0": return false
        default: return fallback
        }
    }

    public func setFlag(_ id: String, _ on: Bool) {
        guard let d = PrefDefs.def(id), case .flag = d.kind else { return }
        write(id, on ? "1" : "0")
    }

    public func choice(_ id: String) -> String {
        guard let d = PrefDefs.def(id), case .choice(let list, let fallback) = d.kind else { return "" }
        if let r = raw(id), list.contains(r) { return r }
        return fallback
    }

    public func setChoice(_ id: String, _ value: String) {
        guard let d = PrefDefs.def(id), case .choice(let list, _) = d.kind, list.contains(value) else { return }
        write(id, value)
    }

    public func count(_ id: String) -> Int {
        guard let d = PrefDefs.def(id), case .count(let list, let fallback) = d.kind else { return 0 }
        if let r = raw(id), let n = Int(r), list.contains(n) { return n }
        return fallback
    }

    public func setCount(_ id: String, _ value: Int) {
        guard let d = PrefDefs.def(id), case .count(let list, _) = d.kind, list.contains(value) else { return }
        write(id, String(value))
    }

    public func time(_ id: String) -> String {
        guard let d = PrefDefs.def(id), case .time(let fallback) = d.kind else { return "" }
        if let r = raw(id), PrefDefs.isHM(r) { return r }
        return fallback
    }

    public func setTime(_ id: String, _ value: String) {
        guard let d = PrefDefs.def(id), case .time = d.kind, PrefDefs.isHM(value) else { return }
        write(id, value)
    }

    public func shiftTime(_ id: String, by delta: Int) {
        setTime(id, PrefDefs.shiftTime(time(id), by: delta))
    }
}
