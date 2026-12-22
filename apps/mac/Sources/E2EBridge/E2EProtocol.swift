import Foundation
import OrreryBridge

public enum E2ECode: String, Sendable, CaseIterable {
    case notFound = "not_found"
    case ambiguous
    case timeout
    case disabled
    case offscreen
    case badArgs = "bad_args"
    case forbidden
    case unsupported
}

public struct E2EFailure: Error, Sendable, Equatable {
    public let code: E2ECode
    public let message: String
    public let timeoutMs: Int

    public init(_ code: E2ECode, _ message: String, timeoutMs: Int = 0) {
        self.code = code
        self.message = message
        self.timeoutMs = timeoutMs
    }

    public static func notFound(_ m: String) -> E2EFailure { E2EFailure(.notFound, m) }
    public static func badArgs(_ m: String) -> E2EFailure { E2EFailure(.badArgs, m) }
    public static func unsupported(_ m: String) -> E2EFailure { E2EFailure(.unsupported, m) }
    public static func forbidden(_ m: String) -> E2EFailure { E2EFailure(.forbidden, m) }
}

public struct E2EBounds: Sendable, Equatable, Codable {
    public var x: Double
    public var y: Double
    public var w: Double
    public var h: Double

    public init(x: Double, y: Double, w: Double, h: Double) {
        let finite = [x, y, w, h].allSatisfy(\.isFinite)
        self.x = finite ? x : 0
        self.y = finite ? y : 0
        self.w = finite ? w : 0
        self.h = finite ? h : 0
    }

    public var center: (x: Double, y: Double) { (x + w / 2, y + h / 2) }

    public func contains(_ o: E2EBounds) -> Bool {
        o.x >= x - 0.5 && o.y >= y - 0.5 && o.x + o.w <= x + w + 0.5 && o.y + o.h <= y + h + 0.5
    }

    public func intersects(_ o: E2EBounds) -> Bool {
        x < o.x + o.w && o.x < x + w && y < o.y + o.h && o.y < y + h
    }
}

public struct E2ENode: Sendable, Equatable, Codable {
    public var id: String
    public var role: String
    public var label: String
    public var value: String
    public var bounds: E2EBounds
    public var enabled: Bool
    public var focused: Bool
    public var visible: Bool
    public var children: [E2ENode]

    public init(id: String, role: String, label: String = "", value: String = "", bounds: E2EBounds, enabled: Bool = true, focused: Bool = false, visible: Bool = true, children: [E2ENode] = []) {
        self.id = id
        self.role = role
        self.label = label
        self.value = value
        self.bounds = bounds
        self.enabled = enabled
        self.focused = focused
        self.visible = visible
        self.children = children
    }

    public var flat: [E2ENode] { [self] + children.flatMap(\.flat) }

    public var json: JSONValue { E2EJSON.encode(self) }
}

public enum E2EJSON {
    public static func encode<T: Encodable>(_ v: T) -> JSONValue {
        guard let data = try? JSONEncoder().encode(v), let out = try? JSONDecoder().decode(JSONValue.self, from: data) else { return .null }
        return out
    }

    public static func parse(_ text: String) -> JSONValue? {
        guard let data = text.data(using: .utf8) else { return nil }
        return try? JSONDecoder().decode(JSONValue.self, from: data)
    }

    public static func text(_ v: JSONValue) -> String {
        guard let data = try? JSONEncoder().encode(v) else { return "null" }
        return String(decoding: data, as: UTF8.self)
    }

    public static func ok(_ result: JSONValue) -> String {
        text(.object(["ok": .bool(true), "result": result]))
    }

    public static func fail(_ f: E2EFailure) -> String {
        text(.object(["ok": .bool(false), "error": .object(["code": .string(f.code.rawValue), "message": .string(f.message), "timeoutMs": .number(Double(f.timeoutMs))])]))
    }
}

extension JSONValue {
    func at(_ key: String) -> JSONValue? {
        guard let v = self[key], v != .null else { return nil }
        return v
    }

    public static func obj(_ pairs: KeyValuePairs<String, JSONValue>) -> JSONValue {
        var d: [String: JSONValue] = [:]
        for (k, v) in pairs { d[k] = v }
        return .object(d)
    }
}
