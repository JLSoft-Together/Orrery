import Foundation
import Observation
import OrreryBridge

public struct BugItem: Sendable, Equatable, Identifiable {
    public var name: String
    public var bytes: Int
    public var kind: String
    public var id: String { name }
}

public struct BugPreview: Sendable, Equatable {
    public var items: [BugItem]
    public var limit: Int

    public init?(_ v: JSONValue) {
        guard v["ok"]?.bool == true else { return nil }
        items = (v["items"]?.array ?? []).compactMap { i in
            guard let name = i["name"]?.string, let kind = i["kind"]?.string, kind != "dump" else { return nil }
            return BugItem(name: name, bytes: max(0, i["bytes"]?.int ?? 0), kind: kind)
        }
        limit = v["limit"]?.int ?? 0
    }

    public var total: Int { items.reduce(0) { $0 + $1.bytes } }
    public var over: Bool { limit > 0 && total > limit }
}

public struct BugSaved: Sendable, Equatable {
    public var path: String
    public var files: Int
    public var cut: Int
    public var skipped: Int
}

public enum BugDiagnostics {
    public static func text(version: String, build: String, system: String, locale: String, dataDir: String?, home: String) -> String {
        var lines = ["Orrery \(version) (\(build))", "OS: \(system)", "Locale: \(locale)"]
        if let dataDir { lines.append("Data: \(dataDir)") }
        return clean(lines.joined(separator: "\n"), home: home)
    }

    public static func clean(_ text: String, home: String) -> String {
        let trimmed = home.hasSuffix("/") ? String(home.dropLast()) : home
        let short = trimmed.count > 1 ? text.replacingOccurrences(of: trimmed, with: "~") : text
        return ShareMask.text(short)
    }
}

@MainActor
@Observable
public final class BugReportModel {
    public enum Busy: Sendable, Equatable {
        case save, copy
    }

    @ObservationIgnored public var hub: ChannelHub?
    public private(set) var loading = false
    public private(set) var preview: BugPreview?
    public private(set) var page = ""
    public private(set) var busy: Busy?
    public private(set) var copied: String?
    public private(set) var saved: BugSaved?
    public private(set) var failure: String?
    @ObservationIgnored private var epoch = 0

    public init() {}

    private func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        guard let hub else { return .failure(.offline) }
        return await hub.call(channel, args)
    }

    public func open(page text: String) async {
        guard !loading, preview == nil else { return }
        let mine = epoch
        loading = true
        failure = nil
        saved = nil
        copied = nil
        page = text
        let reply = await call("ccm:bug-report-preview", [])
        guard mine == epoch else { return }
        loading = false
        guard case .success(let v) = reply, let next = BugPreview(v) else {
            failure = "m11.bug.err.failed"
            return
        }
        preview = next
    }

    public func save() async {
        guard preview != nil, busy == nil else { return }
        let mine = epoch
        busy = .save
        failure = nil
        let request: JSONValue = .object(["page": .string(page), "errors": .string(""), "dumps": .bool(false)])
        let reply = await call("ccm:bug-report-save", [request])
        guard mine == epoch else { return }
        busy = nil
        guard case .success(let v) = reply else {
            failure = "m11.bug.err.failed"
            return
        }
        guard v["ok"]?.bool == true else {
            switch v["code"]?.string {
            case "cancel": break
            case "io": failure = "m11.bug.err.io"
            default: failure = "m11.bug.err.failed"
            }
            return
        }
        saved = BugSaved(path: v["path"]?.string ?? "", files: v["files"]?.int ?? 0, cut: v["cut"]?.array?.count ?? 0, skipped: v["skipped"]?.array?.count ?? 0)
        preview = nil
        copied = nil
    }

    public func copy(read: @MainActor () -> String?) async {
        guard preview != nil, busy == nil else { return }
        let mine = epoch
        busy = .copy
        failure = nil
        let reply = await call("ccm:logs", [.string("copy"), .string(page)])
        guard mine == epoch else { return }
        busy = nil
        guard case .success(let v) = reply, v["ok"]?.bool == true, let text = read() else {
            failure = "m11.bug.err.copy"
            return
        }
        copied = text
    }

    public func close() {
        guard busy == nil else { return }
        reset()
    }

    public func leave() {
        reset()
        saved = nil
    }

    private func reset() {
        epoch += 1
        loading = false
        busy = nil
        preview = nil
        copied = nil
        failure = nil
    }
}
