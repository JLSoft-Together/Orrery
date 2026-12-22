import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum BuildTab: String, CaseIterable, Sendable {
    case result, history, compare
}

@MainActor
@Observable
public final class BuildCheckModel {
    public let root: String
    public var tab: BuildTab = .result
    public private(set) var path: String?
    public private(set) var checked: JSONValue = .null
    public private(set) var history: Load<[JSONValue]> = .idle
    public private(set) var machine = ""
    public private(set) var picked: [String] = []
    public private(set) var compared: JSONValue = .null
    public private(set) var working = false
    public private(set) var error: String?
    public var confirmSkip = false
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var generation = 0

    public init(hub: ChannelHub, root: String) {
        self.hub = hub
        self.root = root
    }

    private var entryId: String? { checked["entry"]?.opt("id") }
    public var canSkip: Bool { checked.flag("blocked") && !checked.flag("skipped") && entryId != nil && !working }
    public var canCompare: Bool { picked.count == 2 && !working }
    public var fileName: String { path.map { ($0 as NSString).lastPathComponent } ?? "" }

    private func begin() -> Int {
        generation += 1
        working = true
        error = nil
        return generation
    }

    private func finish(_ mine: Int, _ r: Result<JSONValue, ChannelError>) -> JSONValue? {
        guard mine == generation else { return nil }
        working = false
        switch r {
        case .success(let v):
            if v.object != nil && !v.flag("ok") {
                error = HostL10n.t("buildCheck.error.\(v.opt("error") ?? "read-failed")")
                return nil
            }
            return v
        case .failure(let e):
            error = e.shown
            return nil
        }
    }

    public func pick() async {
        guard !working else { return }
        let mine = begin()
        let r = await hub.call("ccm:build-pick", [.string(root)])
        guard mine == generation else { return }
        working = false
        switch r {
        case .success(let v):
            guard let p = v.string else { return }
            path = p
            tab = .result
            await check(cached: true)
        case .failure(let e):
            error = e.shown
        }
    }

    public func check(cached: Bool) async {
        guard let p = path else { return }
        checked = .null
        let mine = begin()
        let r = await hub.call("ccm:build-check", [.object(["root": .string(root), "path": .string(p), "cached": .bool(cached)])])
        if let v = finish(mine, r) { checked = v }
    }

    public func skip() async {
        guard canSkip, let id = entryId else { return }
        confirmSkip = false
        let mine = begin()
        let r = await hub.call("ccm:build-skip", [.object(["root": .string(root), "id": .string(id)])])
        guard finish(mine, r) != nil, var o = checked.object else { return }
        o["skipped"] = .bool(true)
        o["blocked"] = .bool(false)
        checked = .object(o)
    }

    public func show(_ next: BuildTab) async {
        tab = next
        error = nil
        if next == .history { await loadHistory() }
    }

    public func loadHistory() async {
        history = .loading
        picked = []
        let mine = begin()
        let r = await hub.call("ccm:build-history", [.object(["root": .string(root)])])
        guard mine == generation else { return }
        if let v = finish(mine, r) {
            machine = v.text("machine")
            history = .ready(v.objects("entries"))
        } else {
            history = .failed(.failed(error ?? ""))
        }
    }

    public func toggle(_ id: String) {
        if let i = picked.firstIndex(of: id) {
            picked.remove(at: i)
        } else {
            picked.append(id)
            if picked.count > 2 { picked.removeFirst() }
        }
    }

    public func compare() async {
        guard canCompare else { return }
        let (a, b) = (picked[0], picked[1])
        tab = .compare
        compared = .null
        let mine = begin()
        let r = await hub.call("ccm:build-compare", [.object(["root": .string(root), "a": .string(a), "b": .string(b)])])
        if let v = finish(mine, r) { compared = v }
    }
}

public enum ApkSide: Sendable { case older, newer }

@MainActor
@Observable
public final class ApkCompareModel {
    public private(set) var older: String?
    public private(set) var newer: String?
    public private(set) var rows: [RunInfo] = []
    public private(set) var working = false
    public private(set) var error: String?
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var generation = 0

    public init(hub: ChannelHub) {
        self.hub = hub
    }

    public var ready: Bool { older != nil && newer != nil }

    public func pick(_ side: ApkSide) async {
        guard !working else { return }
        let mine = generation
        let r = await hub.call("ccm:apk-pick", [.null])
        guard mine == generation else { return }
        switch r {
        case .success(let v):
            guard let p = v.string else { return }
            if side == .older { older = p } else { newer = p }
            await compare()
        case .failure(let e):
            error = e.shown
        }
    }

    public func swap() async {
        guard ready, !working else { return }
        (older, newer) = (newer, older)
        await compare()
    }

    public func compare() async {
        generation += 1
        let mine = generation
        rows = []
        error = nil
        guard let old = older, let new = newer else { return }
        working = true
        let first = await hub.call("ccm:apk-compare", [.object(["path": .string(new), "other": .string(old)])])
        guard mine == generation else { return }
        guard let forward = accept(first) else { return }
        let second = await hub.call("ccm:apk-compare", [.object(["path": .string(old), "other": .string(new)])])
        guard mine == generation else { return }
        guard let backward = accept(second) else { return }
        working = false
        rows = BuildFormat.apkRows(diff: forward["diff"] ?? .null, older: forward["other"] ?? .null, newer: backward["other"] ?? .null)
    }

    private func accept(_ r: Result<JSONValue, ChannelError>) -> JSONValue? {
        switch r {
        case .success(let v):
            if v.flag("ok") { return v }
            error = HostL10n.t("apkSize.error.\(v.opt("error") ?? "read-failed")")
        case .failure(let e):
            error = e.shown
        }
        working = false
        return nil
    }
}
