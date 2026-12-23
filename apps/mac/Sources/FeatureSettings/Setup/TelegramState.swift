import Foundation
import OrreryBridge

public enum TeleStep: Int, Sendable, CaseIterable {
    case token, pair, enable, ready

    public var key: String {
        switch self {
        case .token: "m4.tele.step.token"
        case .pair: "m4.tele.step.pair"
        case .enable: "m4.tele.step.enable"
        case .ready: "m4.tele.step.ready"
        }
    }
}

public struct TeleRoute: Sendable, Equatable, Identifiable {
    public var project: String
    public var label: String
    public var place: String?
    public var chat: String
    public var thread: Int?
    public var broken: Bool
    public var error: String?
    public var id: String { project }

    init?(_ v: JSONValue) {
        guard let project = v["project"]?.string else { return nil }
        self.project = project
        label = v["label"]?.string ?? TeleState.projectName(project)
        place = v["where"]?.string
        chat = v["chatId"]?.string ?? ""
        thread = v["threadId"]?.int
        broken = v["broken"]?.bool ?? false
        error = v["lastError"]?.string.map { String(SetupText.clean($0).prefix(80)) }
    }
}

public struct TeleTopic: Sendable, Equatable, Identifiable {
    public var id: Int
    public var name: String
}

public struct TeleChat: Sendable, Equatable, Identifiable {
    public var id: String
    public var title: String
    public var ready: Bool
    public var topics: [TeleTopic] = []

    public static func forums(_ v: JSONValue) -> [TeleChat] {
        (v["chats"]?.array ?? []).compactMap { c in
            guard c["isForum"]?.bool == true, let id = c["chatId"]?.string else { return nil }
            let topics = (c["topics"]?.array ?? []).compactMap { t in t["threadId"]?.int.map { TeleTopic(id: $0, name: t["name"]?.string ?? "#\($0)") } }
            return TeleChat(id: id, title: c["title"]?.string ?? id, ready: c["botAdmin"]?.bool == true && c["canManageTopics"]?.bool == true, topics: topics)
        }
    }
}

public struct TeleState: Sendable, Equatable {
    public var configured = false
    public var keychain = true
    public var bot: String?
    public var owner: String?
    public var enabled = false
    public var receiving = false
    public var lastError: String?
    public var routes: [TeleRoute] = []
    public var quiet: TeleQuiet?
    public var summary: TeleSummary?
    public var brief: TeleBrief?
    public var templates: [TeleTemplate]?

    public init(_ v: JSONValue?) {
        guard let v else { return }
        configured = v["configured"]?.bool ?? false
        keychain = v["keychain"]?.bool ?? true
        bot = Self.text(v["bot"])
        if let o = v["owner"], o.object != nil { owner = Self.text(o["name"]) ?? "?" }
        enabled = v["enabled"]?.bool ?? false
        receiving = v["receiving"]?.bool ?? false
        lastError = Self.text(v["lastError"]).map { SetupText.clean($0) }
        routes = (v["routes"]?.array ?? []).compactMap(TeleRoute.init)
        quiet = TeleQuiet(v["quiet"])
        summary = TeleSummary(v["summary"])
        brief = TeleBrief(v["brief"])
        templates = v["templates"]?.array?.compactMap(TeleTemplate.init)
    }

    private static func text(_ v: JSONValue?) -> String? {
        v?.string.flatMap { $0.isEmpty ? nil : $0 }
    }

    static func projectName(_ dir: String) -> String {
        dir.split(separator: "/").last.map(String.init) ?? dir
    }

    public var step: TeleStep {
        if !configured { return .token }
        if owner == nil { return .pair }
        return enabled ? .ready : .enable
    }

    public func done(_ s: TeleStep) -> Bool {
        s.rawValue < step.rawValue || (s == .ready && step == .ready)
    }

    public var botLabel: String? { bot.map { "@\($0)" } }
}

public struct TelePairing: Sendable, Equatable {
    public var code: String
    public var until: Double
    public var bot: String?

    init?(_ v: JSONValue, now: Double) {
        guard v["owner"]?.object == nil, let code = v["pairCode"]?.string, !code.isEmpty,
              let until = v["pairUntil"]?.number, until > now else { return nil }
        self.code = code
        self.until = until
        bot = TeleState(v).bot
    }

    public func left(_ now: Double) -> Int { Int(((until - now) / 1000).rounded(.up)) }

    public var link: String? {
        guard let bot, bot.wholeMatch(of: /[A-Za-z][A-Za-z0-9_]{3,31}/) != nil, code.wholeMatch(of: /[0-9]{6}/) != nil else { return nil }
        return "https://t.me/\(bot)?start=\(code)"
    }

    static func scrub(_ v: JSONValue) -> JSONValue {
        guard case .object(var o) = v else { return v }
        o["pairCode"] = nil
        o["pairUntil"] = nil
        return .object(o)
    }
}
