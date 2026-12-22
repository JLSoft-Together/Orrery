import Foundation
@preconcurrency import OrreryFFI

public struct LibsScan: Sendable, Equatable {
    public var deps: JSONValue
    public var queries: JSONValue
    public var vulnQueries: JSONValue
}

public struct HttpItem: Sendable, Equatable {
    public var method: String
    public var label: String
    public var startLine: Int
    public var endLine: Int
}

public struct HttpBuilt: Sendable, Equatable {
    public var method: String
    public var url: String
    public var headers: [(String, String)]
    public var body: String
    public var missing: [String]

    public static func == (a: HttpBuilt, b: HttpBuilt) -> Bool {
        a.method == b.method && a.url == b.url && a.headers.elementsEqual(b.headers, by: ==) && a.body == b.body && a.missing == b.missing
    }
}

public enum RunToolsCore {
    public static func scanDeps(fileName: String, text: String) -> LibsScan? {
        guard let raw = libsScan(fileName: fileName, text: text), let v = JSONValue.parse(raw) else { return nil }
        return LibsScan(deps: v["deps"] ?? .array([]), queries: v["queries"] ?? .array([]), vulnQueries: v["vulnQueries"] ?? .array([]))
    }

    public static func libsReportValue(path: String, deps: JSONValue, lookups: JSONValue, vulns: JSONValue) -> JSONValue {
        JSONValue.parse(libsReport(path: path, depsJson: deps.jsonText, lookupsJson: lookups.jsonText, vulnsJson: vulns.jsonText)) ?? .null
    }
}

public enum HttpFileCore {
    public static func isHttpFile(_ path: String) -> Bool { httpIsFile(path: path) }

    public static func items(_ text: String) -> [HttpItem] {
        httpItems(text: text).map { HttpItem(method: $0.method, label: $0.label, startLine: Int(clamping: $0.startLine), endLine: Int(clamping: $0.endLine)) }
    }

    public static func envNames(_ publicText: String?, _ privateText: String?) -> [String] {
        httpEnvList(public: publicText, private: privateText)
    }

    public static func envValid(_ text: String) -> Bool { httpEnvValid(text: text) }

    public static func build(_ text: String, index: Int, publicText: String?, privateText: String?, env: String?) -> HttpBuilt? {
        httpBuild(text: text, index: UInt64(max(index, 0)), public: publicText, private: privateText, env: env).map {
            HttpBuilt(method: $0.method, url: $0.url, headers: $0.headers.map { ($0.name, $0.value) }, body: $0.body, missing: $0.missing)
        }
    }

    public static func pretty(_ body: String, contentType: String?) -> String? { httpPretty(body: body, contentType: contentType) }

    public static func tone(_ status: Double) -> String { httpStatusTone(status: status) }

    public static func secretHeader(_ name: String) -> Bool { httpHeaderSecret(name: name) }
}
