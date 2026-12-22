import Foundation
import OrreryBridge
import OrreryUI

public struct ToolFail: Error, Sendable, Equatable {
    public var code: String
    public var key: String
    public var detail: String

    static let known: Set<String> = [
        "cancelled", "busy", "noCli", "badInput", "badArg", "timeout", "needsTerminal", "failed", "invalid", "notFound", "readOnly",
        "orrery", "unreadable", "changed", "denied", "notTestable", "spawn", "risky", "locked", "io", "conflict", "too-large", "missing",
        "write", "read", "unavailable",
    ]

    public init(code: String, detail: String = "") {
        self.code = code
        key = "m9.err.\(Self.known.contains(code) ? code : "failed")"
        self.detail = AgentMask.mask(detail)
    }

    public init(_ error: ChannelError) {
        code = "channel"
        key = error.key
        detail = AgentMask.mask(error.detail)
    }

    public var silent: Bool { code == "cancelled" }

    public var message: String {
        detail.isEmpty ? L.s(key) : "\(L.s(key)) \(detail)"
    }

    public static func of(_ reply: Result<JSONValue, ChannelError>) -> ToolFail? {
        switch reply {
        case .failure(let e):
            return ToolFail(e)
        case .success(let v):
            guard case .object = v else { return ToolFail(code: "failed") }
            guard v["ok"]?.bool == false else { return nil }
            return ToolFail(code: v["code"]?.string ?? v["error"]?.string ?? "failed", detail: v["detail"]?.string ?? "")
        }
    }
}

public enum ToolState<T: Sendable & Equatable>: Sendable, Equatable {
    case loading
    case ready(T)
    case failed(ToolFail)

    public var value: T? {
        if case .ready(let v) = self { return v }
        return nil
    }

    public var fail: ToolFail? {
        if case .failed(let f) = self { return f }
        return nil
    }

    public static func from(_ reply: Result<JSONValue, ChannelError>, _ parse: (JSONValue) -> T) -> ToolState {
        if let f = ToolFail.of(reply) { return .failed(f) }
        if case .success(let v) = reply { return .ready(parse(v)) }
        return .failed(ToolFail(code: "failed"))
    }
}

extension JSONValue {
    var texts: [String] { array?.compactMap(\.string) ?? [] }
}
