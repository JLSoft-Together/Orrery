import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum HttpPanelTab: Sendable, Hashable {
    case body, headers
}

public struct HttpReplyInfo: Equatable, Sendable {
    public var status: Int
    public var statusText: String
    public var headers: [(String, String)]
    public var body: String
    public var binary: Bool
    public var truncated: Bool
    public var size: Int64
    public var timeMs: Int
    public var tone: String

    public static func == (a: HttpReplyInfo, b: HttpReplyInfo) -> Bool {
        a.status == b.status && a.statusText == b.statusText && a.headers.elementsEqual(b.headers, by: ==) && a.body == b.body
            && a.binary == b.binary && a.truncated == b.truncated && a.size == b.size && a.timeMs == b.timeMs && a.tone == b.tone
    }
}

public enum HttpOutcomeInfo: Equatable, Sendable {
    case reply(HttpReplyInfo)
    case failed(String)
}

@MainActor
@Observable
public final class HttpPanelModel {
    public static let envFiles = ["http-client.env.json", "http-client.private.env.json"]
    public static let envLevels = 8
    public static let envKey = "ccm.http.env"
    public static let envKeep = 100
    public static let bodyMax = 20_000
    public static let requestsShown = 200
    public static let masked = "•••"

    public private(set) var open = false
    public var tab = HttpPanelTab.body
    public private(set) var path: String?
    public private(set) var items: [HttpItem] = []
    public private(set) var envs: [String] = []
    public private(set) var env: String?
    public private(set) var sending: Int?
    public private(set) var outcome: HttpOutcomeInfo?
    public private(set) var missing: [String] = []
    @ObservationIgnored private var sendId: String?
    @ObservationIgnored private var publicText: String?
    @ObservationIgnored private var privateText: String?
    @ObservationIgnored private var sequence = 0
    @ObservationIgnored private var parseToken = 0
    @ObservationIgnored private var envToken = 0
    @ObservationIgnored let hub: ChannelHub
    @ObservationIgnored private let defaults: UserDefaults

    public init(hub: ChannelHub, defaults: UserDefaults = .standard) {
        self.hub = hub
        self.defaults = defaults
    }

    public static func supports(_ path: String?) -> Bool {
        path.map(HttpFileCore.isHttpFile) ?? false
    }

    public func show(_ next: String?) async {
        guard next != path else { return }
        path = next
        await cancel()
        sendId = nil
        sending = nil
        outcome = nil
        missing = []
        items = []
        envs = []
        env = nil
        publicText = nil
        privateText = nil
        parseToken += 1
        envToken += 1
        if open { await reloadEnv() }
    }

    public func toggle() async {
        open.toggle()
        if open {
            await reloadEnv()
        } else {
            envToken += 1
            publicText = nil
            privateText = nil
        }
    }

    public func parse(_ text: String) async {
        parseToken += 1
        let mine = parseToken
        let found = await Task.detached { HttpFileCore.items(text) }.value
        guard mine == parseToken else { return }
        items = found
    }

    static func parent(_ path: String) -> String {
        (path as NSString).deletingLastPathComponent
    }

    static func envDirs(_ path: String) -> [String] {
        var out: [String] = []
        var cur = parent(path)
        for _ in 0..<envLevels {
            out.append(cur)
            let up = parent(cur)
            if up == cur || up.isEmpty { break }
            cur = up
        }
        return out
    }

    private func readEnv(_ file: String) async -> String? {
        guard case .success(let v) = await hub.call("ccm:read-file", [.string(file)]), v["kind"]?.string == "text",
              let text = v["text"]?.string, HttpFileCore.envValid(text) else { return nil }
        return text
    }

    public func reloadEnv() async {
        guard let path, Self.supports(path) else { return }
        envToken += 1
        let mine = envToken
        var found: (String?, String?) = (nil, nil)
        for dir in Self.envDirs(path) {
            let base = dir.hasSuffix("/") ? dir : dir + "/"
            let publicFound = await readEnv(base + Self.envFiles[0])
            let privateFound = await readEnv(base + Self.envFiles[1])
            guard mine == envToken else { return }
            if publicFound != nil || privateFound != nil {
                found = (publicFound, privateFound)
                break
            }
        }
        (publicText, privateText) = found
        envs = HttpFileCore.envNames(publicText, privateText)
        let saved = (defaults.dictionary(forKey: Self.envKey) as? [String: String])?[Self.parent(path)]
        env = [env, saved].compactMap { $0 }.first { envs.contains($0) } ?? envs.first
    }

    public func pick(_ name: String) {
        guard let path else { return }
        env = name
        missing = []
        var map = (defaults.dictionary(forKey: Self.envKey) as? [String: String]) ?? [:]
        let folder = Self.parent(path)
        if map[folder] == nil, map.count >= Self.envKeep, let drop = map.keys.sorted().first { map[drop] = nil }
        map[folder] = name
        defaults.set(map, forKey: Self.envKey)
    }

    public func send(_ index: Int, text: String) async {
        guard sending == nil, let built = HttpFileCore.build(text, index: index, publicText: publicText, privateText: privateText, env: env) else { return }
        outcome = nil
        missing = built.missing
        guard built.missing.isEmpty else { return }
        sequence += 1
        let id = "files-http-\(ObjectIdentifier(self).hashValue)-\(sequence)"
        sendId = id
        sending = index
        let headers = built.headers.map { JSONValue.array([.string($0.0), .string($0.1)]) }
        let reply = await hub.call("ccm:http-send", [.object([
            "id": .string(id), "method": .string(built.method), "url": .string(built.url), "headers": .array(headers), "body": .string(built.body),
        ])])
        guard sendId == id else { return }
        sendId = nil
        sending = nil
        outcome = Self.parseOutcome(reply)
    }

    public func cancel() async {
        guard let id = sendId else { return }
        _ = await hub.call("ccm:http-cancel", [.string(id)])
    }

    static func errorKey(_ code: String?) -> String {
        switch code {
        case "declined": "files.http.err.declined"
        case "bad-request": "files.http.err.badRequest"
        case "get-body": "files.http.err.getBody"
        case "cancelled", "canceled": "files.http.err.cancelled"
        case "timeout": "files.http.err.timeout"
        default: "files.http.err.failed"
        }
    }

    static func parseOutcome(_ reply: Result<JSONValue, ChannelError>) -> HttpOutcomeInfo {
        guard case .success(let v) = reply else { return .failed("files.http.err.failed") }
        guard v["ok"]?.bool == true else { return .failed(errorKey(v["error"]?.string)) }
        let headers: [(String, String)] = (v["headers"]?.array ?? []).compactMap { pair in
            guard let p = pair.array, p.count >= 2, let k = p[0].string, let value = p[1].string else { return nil }
            return (k, HttpFileCore.secretHeader(k) ? masked : value)
        }
        let type = headers.first { $0.0.lowercased() == "content-type" }?.1
        let raw = v["body"]?.string ?? ""
        let body = HttpFileCore.pretty(raw, contentType: type) ?? raw
        let status = v["status"]?.int ?? 0
        return .reply(HttpReplyInfo(
            status: status, statusText: v["statusText"]?.string ?? "", headers: headers,
            body: String(body.unicodeScalars.prefix(bodyMax)), binary: v["binary"]?.bool ?? false,
            truncated: v["truncated"]?.bool ?? false, size: Int64(v["size"]?.number ?? 0), timeMs: v["timeMs"]?.int ?? 0,
            tone: HttpFileCore.tone(Double(status))
        ))
    }
}

extension FilesModel {
    public func makeHttpPanel(defaults: UserDefaults = .standard) -> HttpPanelModel? {
        desk.map { HttpPanelModel(hub: $0.hub, defaults: defaults) }
    }

    public var currentText: String {
        edit?.editor.text ?? lines.map(\.text).joined(separator: "\n")
    }
}
