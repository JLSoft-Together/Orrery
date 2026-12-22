import Foundation
import OrreryBridge
import OrreryUI

public enum RemoteLoad<T: Sendable & Equatable>: Sendable, Equatable {
    case idle, loading
    case ready(T)
    case failed(CoreOpError)

    public var value: T? {
        if case .ready(let v) = self { return v }
        return nil
    }

    public var error: CoreOpError? {
        if case .failed(let e) = self { return e }
        return nil
    }
}

public struct PullRequest: Sendable, Equatable {
    public var number: Int
    public var title: String
    public var url: String
    public var state: String
    public var draft: Bool
    public var head: String
    public var headSha: String
    public var base: String
    public var mergeable: Bool?
    public var mergeableState: String?

    static func parse(_ v: JSONValue?) -> PullRequest? {
        guard let v, let number = v["number"]?.int else { return nil }
        return PullRequest(
            number: number, title: v["title"]?.string ?? "", url: v["url"]?.string ?? "", state: v["state"]?.string ?? "",
            draft: v["draft"]?.bool ?? false, head: v["head"]?.string ?? "", headSha: v["headSha"]?.string ?? "",
            base: v["base"]?.string ?? "", mergeable: v["mergeable"]?.bool, mergeableState: v["mergeableState"]?.string
        )
    }
}

public enum MergeGate: String, Sendable, Equatable {
    case ready, draft, closed, conflicts, blocked, checking

    public init(_ pr: PullRequest) {
        if pr.state.lowercased() != "open" {
            self = .closed
        } else if pr.draft {
            self = .draft
        } else if pr.mergeable == false || pr.mergeableState == "dirty" {
            self = .conflicts
        } else if pr.mergeableState == "blocked" {
            self = .blocked
        } else if pr.mergeable == nil {
            self = .checking
        } else {
            self = .ready
        }
    }

    public var key: String { "m3.pr.gate." + rawValue }

    public var status: SessionStatus {
        switch self {
        case .ready: .done
        case .conflicts, .blocked: .error
        case .checking: .working
        case .draft, .closed: .idle
        }
    }
}

public enum MergeMethod: String, Sendable, Equatable, CaseIterable {
    case squash, merge, rebase

    public var key: String { "m3.pr.method." + rawValue }
}

public enum CiState: String, Sendable, Equatable {
    case none, neutral, success, failure, pending

    public init(wire: String?) {
        self = CiState(rawValue: wire ?? "") ?? .none
    }

    public var key: String { "m3.ci." + rawValue }

    public var status: SessionStatus {
        switch self {
        case .success: .done
        case .failure: .error
        case .pending: .working
        case .none, .neutral: .idle
        }
    }
}

public struct CiRun: Sendable, Equatable {
    public var name: String
    public var state: CiState
    public var url: String?
    public var jobId: Int?
}

public struct CiReport: Sendable, Equatable {
    public var state: CiState
    public var runs: [CiRun]
    public var sha: String

    static func parse(_ v: JSONValue) -> CiReport {
        CiReport(
            state: CiState(wire: v["state"]?.string),
            runs: v["runs"]?.array?.map { r in
                CiRun(
                    name: r["name"]?.string ?? "", state: CiState(wire: r["state"]?.string),
                    url: r["url"]?.string.flatMap { RemoteText.web($0) == nil ? nil : $0 },
                    jobId: r["jobId"]?.int.flatMap { $0 > 0 ? $0 : nil }
                )
            } ?? [],
            sha: v["sha"]?.string ?? ""
        )
    }
}

public struct CiLog: Sendable, Equatable {
    public static let shown = 200

    public var lines: [String]
    public var cut: Bool
}

public struct IssueRow: Sendable, Equatable, Identifiable {
    public var number: Int
    public var title: String
    public var labels: [String]
    public var author: String?
    public var url: String?
    public var id: Int { number }

    static func parse(_ v: JSONValue) -> IssueRow? {
        guard let number = v["number"]?.int else { return nil }
        return IssueRow(number: number, title: v["title"]?.string ?? "", labels: v["labels"]?.array?.compactMap(\.string) ?? [], author: v["author"]?.string, url: v["url"]?.string)
    }
}

public struct IssueDetail: Sendable, Equatable {
    public var number: Int
    public var title: String
    public var body: String
    public var cut: Bool
    public var labels: [String]
    public var state: String?
    public var url: String?

    static func parse(_ v: JSONValue?) -> IssueDetail? {
        guard let v, let number = v["number"]?.int else { return nil }
        return IssueDetail(
            number: number, title: v["title"]?.string ?? "", body: v["body"]?.string ?? "", cut: v["cut"]?.bool ?? false,
            labels: v["labels"]?.array?.compactMap(\.string) ?? [], state: v["state"]?.string, url: v["url"]?.string
        )
    }
}

public struct PrBases: Sendable, Equatable {
    public static let max = 8

    public var defaultBranch: String
    public var branches: [String]

    public func choices(head: String) -> [String] {
        var out: [String] = []
        for b in [defaultBranch] + branches where !b.isEmpty && b != head && !out.contains(b) { out.append(b) }
        return Array(out.prefix(Self.max))
    }
}

public struct PrForm: Sendable, Equatable {
    public static let titleMax = 256
    public static let bodyMax = 60_000

    public var head: String
    public var title: String
    public var body = ""
    public var bases: RemoteLoad<PrBases> = .loading
    public var base: String?
    public var creating = false
    public var error: CoreOpError?

    public var ready: Bool {
        !creating && !title.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty && !head.isEmpty && base.map { !$0.isEmpty && $0 != head } == true
    }

    public static func title(from branch: String) -> String {
        let leaf = branch.split(separator: "/").last.map(String.init) ?? branch
        let spaced = leaf.replacingOccurrences(of: "-", with: " ").replacingOccurrences(of: "_", with: " ").trimmingCharacters(in: .whitespaces)
        return spaced.prefix(1).uppercased() + spaced.dropFirst()
    }
}

public enum RemoteText {
    public static func web(_ raw: String?) -> URL? {
        guard let raw, raw.hasPrefix("https://"), let url = URL(string: raw), url.host() != nil else { return nil }
        return url
    }

    public static func errorKey(_ code: String) -> String {
        switch code {
        case "gh.notGithub": "m3.err.notGithub"
        case "gh.noAccount": "m3.err.noAccount"
        case "gh.noAccess": "m3.err.noAccess"
        case "gh.auth": "m3.err.auth"
        case "gh.scope": "m3.err.scope"
        case "gh.rateLimit": "m3.err.rateLimit"
        case "gh.notFound": "m3.err.notFound"
        case "gh.notMergeable": "m3.err.notMergeable"
        case "gh.conflict": "m3.err.conflict"
        case "gh.invalid", "invalid": "m3.err.invalid"
        case "gh.http", "network": "m3.err.network"
        case "gh.login": "m3.err.login"
        case "gh.missing": "m3.err.missing"
        case "gh.logGone": "m3.err.logGone"
        case "gh.issuesOff": "m3.err.issuesOff"
        case "gh.forkHead": "m3.err.forkHead"
        case "no-remote": "m3.err.noRemote"
        case "timeout": "m3.err.timeout"
        case "denied": "m3.err.denied"
        case "unavailable": "m3.err.unavailable"
        default: "m3.err.failed"
        }
    }

    @MainActor
    public static func error(_ e: CoreOpError, mask: (String) -> String) -> String {
        [L.s(errorKey(e.code)), e.detail.map { String(mask($0).prefix(300)) } ?? ""].filter { !$0.isEmpty }.joined(separator: " ")
    }
}
