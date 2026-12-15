import Foundation

public struct MergeChoices: Sendable, Equatable {
    public var merged: [String]
    public var split: [String]

    public init(merged: [String] = [], split: [String] = []) {
        self.merged = merged
        self.split = split
    }

    public static func pairKey(_ remoteId: String, _ adbId: String) -> String { "\(remoteId)|\(adbId)" }

    public func choosing(_ key: String, merge: Bool) -> MergeChoices {
        let same = (merge ? merged : split).filter { $0 != key } + [key]
        let other = (merge ? split : merged).filter { $0 != key }
        let capped = Array(same.suffix(200))
        return merge ? MergeChoices(merged: capped, split: other) : MergeChoices(merged: other, split: capped)
    }

    public func forgetting(_ key: String) -> MergeChoices {
        MergeChoices(merged: merged.filter { $0 != key }, split: split.filter { $0 != key })
    }
}

public enum RowKind: Sendable { case phone, emulator }
public enum RowLink: Sendable { case hash, chosen }

public struct MergeSuggestion: Sendable, Equatable {
    public var key: String
    public var remoteId: String
    public var adbId: String
    public var remoteName: String
    public var adbName: String
}

public struct DeviceRow: Sendable, Equatable, Identifiable {
    public var key: String
    public var kind: RowKind
    public var name: String
    public var model: String
    public var remote: RemoteDevice?
    public var adb: AdbDevice?
    public var avd: AvdInfo?
    public var link: RowLink?
    public var suggestion: MergeSuggestion?

    public var id: String { key }

    public var isOnline: Bool {
        remote?.state == "connected" || (adb.map { $0.online && $0.state == "ready" } ?? false)
    }
}

public struct MergeInput: Sendable {
    public var remote: [RemoteDevice]
    public var adb: [AdbDevice]
    public var avds: [AvdInfo]
    public var hashes: [String: String]
    public var choices: MergeChoices

    public init(remote: [RemoteDevice] = [], adb: [AdbDevice] = [], avds: [AvdInfo] = [], hashes: [String: String] = [:], choices: MergeChoices = MergeChoices()) {
        self.remote = remote
        self.adb = adb
        self.avds = avds
        self.hashes = hashes
        self.choices = choices
    }
}

public struct MergeResult: Sendable, Equatable {
    public var rows: [DeviceRow]
    public var suggestions: [MergeSuggestion]
}

public enum DeviceMerge {
    private static func squash(_ s: String) -> String {
        String(s.lowercased().filter { $0.isASCII && ($0.isLowercase || $0.isNumber) })
    }

    private static func tokens(_ s: String) -> [String] {
        s.lowercased().split(whereSeparator: { !($0.isASCII && ($0.isLowercase || $0.isNumber)) })
            .map(String.init).filter { $0.count >= 3 && !["android", "phone", "device"].contains($0) }
    }

    public static func sameModel(_ a: String?, _ b: String?) -> Bool {
        let x = squash(a ?? "")
        let y = squash(b ?? "")
        return x.count >= 4 && y.count >= 4 && (x.contains(y) || y.contains(x))
    }

    public static func closeNames(_ a: String, _ b: String) -> Bool {
        let x = squash(a)
        let y = squash(b)
        if x.count >= 3, y.count >= 3, x.contains(y) || y.contains(x) { return true }
        let tb = tokens(b)
        return tokens(a).contains { p in tb.contains { q in p.hasPrefix(q) || q.hasPrefix(p) } }
    }

    private static func modelLine(_ remote: RemoteDevice?, _ adb: AdbDevice?, _ avd: AvdInfo?) -> String {
        if let m = remote?.model, !m.isEmpty { return [m, remote?.os].compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: ", ") }
        if let a = avd {
            let api = a.api.flatMap { $0 != 0 ? "API \($0)" : nil }
            return [a.device ?? a.displayName, api].compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: ", ")
        }
        return adb?.model ?? adb?.product ?? remote?.os ?? ""
    }

    private static func kind(_ adb: AdbDevice?) -> RowKind { adb?.isEmulator == true ? .emulator : .phone }

    public static func merge(_ input: MergeInput) -> MergeResult {
        var avdBySerial: [String: AvdInfo] = [:]
        for a in input.avds { if let s = a.serial { avdBySerial[s] = a } }
        var used: Set<String> = []
        var suggested: Set<String> = []
        var rows: [DeviceRow] = []
        var suggestions: [MergeSuggestion] = []
        var made: [(RemoteDevice, (AdbDevice, RowLink)?)] = []
        for r in input.remote where r.state != "revoked" {
            var m: (AdbDevice, RowLink)?
            if let h = r.adbSerialHash.flatMap({ $0.isEmpty ? nil : $0.lowercased() }),
               let a = input.adb.first(where: { !used.contains($0.id) && input.hashes[$0.id] == h }) {
                m = (a, .hash)
            } else if let a = input.adb.first(where: { !used.contains($0.id) && input.choices.merged.contains(MergeChoices.pairKey(r.deviceId, $0.id)) }) {
                m = (a, .chosen)
            }
            if let (a, _) = m { used.insert(a.id) }
            made.append((r, m))
        }
        for (remote, m) in made {
            var suggestion: MergeSuggestion?
            if m == nil {
                let cand = input.adb.first { a in
                    !a.isEmulator && !used.contains(a.id) && !suggested.contains(a.id)
                        && !input.choices.split.contains(MergeChoices.pairKey(remote.deviceId, a.id))
                        && sameModel(remote.model, a.model) && closeNames(remote.name, a.name)
                }
                if let a = cand {
                    let s = MergeSuggestion(key: MergeChoices.pairKey(remote.deviceId, a.id), remoteId: remote.deviceId, adbId: a.id, remoteName: remote.name, adbName: a.name)
                    suggestions.append(s)
                    suggested.insert(a.id)
                    suggestion = s
                }
            }
            let adb = m?.0
            let avd = adb.flatMap { avdBySerial[$0.id] }
            rows.append(DeviceRow(
                key: avd.map { "v:\($0.name)" } ?? "r:\(remote.deviceId)", kind: kind(adb), name: remote.name,
                model: modelLine(remote, adb, avd), remote: remote, adb: adb, avd: avd, link: m?.1, suggestion: suggestion
            ))
        }
        var taken = Set(rows.map(\.key))
        for a in input.adb where !used.contains(a.id) {
            let avd = avdBySerial[a.id]
            let key = avd.map { "v:\($0.name)" } ?? "a:\(a.id)"
            guard taken.insert(key).inserted else { continue }
            rows.append(DeviceRow(key: key, kind: kind(a), name: avd?.displayName ?? a.name, model: modelLine(nil, a, avd), remote: nil, adb: a, avd: avd, link: nil, suggestion: nil))
        }
        for v in input.avds where v.serial == nil {
            let key = "v:\(v.name)"
            guard taken.insert(key).inserted else { continue }
            rows.append(DeviceRow(key: key, kind: .emulator, name: v.displayName, model: modelLine(nil, nil, v), remote: nil, adb: nil, avd: v, link: nil, suggestion: nil))
        }
        let sorted = rows.enumerated().sorted { a, b in
            if a.element.isOnline != b.element.isOnline { return a.element.isOnline }
            let (x, y) = (a.element.name.lowercased(), b.element.name.lowercased())
            if x != y { return x < y }
            if a.element.name != b.element.name { return a.element.name < b.element.name }
            return a.offset < b.offset
        }
        return MergeResult(rows: sorted.map(\.element), suggestions: suggestions)
    }
}
