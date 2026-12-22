import Foundation

public struct GitRangeCommit: Sendable, Equatable, Identifiable {
    public var hash: String
    public var author: String
    public var time: Date
    public var subject: String
    public var id: String { hash }

    public init(hash: String, author: String, time: Date, subject: String) {
        self.hash = hash
        self.author = author
        self.time = time
        self.subject = subject
    }
}

public struct GitRangeLists: Sendable, Equatable {
    public var upstream: String
    public var incoming: [GitRangeCommit]
    public var outgoing: [GitRangeCommit]

    public init(upstream: String, incoming: [GitRangeCommit], outgoing: [GitRangeCommit]) {
        self.upstream = upstream
        self.incoming = incoming
        self.outgoing = outgoing
    }
}

public protocol GitRangeReading: Sendable {
    func ranges(repo: String) async throws -> GitRangeLists?
    func blob(repo: String, rev: String, path: String, cap: Int) async throws -> Data
}

extension ProcessGitSource: GitRangeReading {
    public static let rangeMax = 200

    public func ranges(repo: String) async throws -> GitRangeLists? {
        _ = try await run(["rev-parse", "--verify", "-q", "HEAD"], repo: repo, cap: 1 << 10)
        let name = try await exec(["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{upstream}"], repo: repo, cap: 1 << 10, input: nil, limit: 10)
        guard name.code == 0 else { return nil }
        let upstream = String(decoding: name.out, as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines)
        let format = ["log", "--no-color", "--max-count=\(Self.rangeMax)", "--format=%H%x1f%an%x1f%at%x1f%s%x00"]
        let incoming = try await run(format + ["HEAD..@{upstream}", "--"], repo: repo, cap: 1 << 18)
        let outgoing = try await run(format + ["@{upstream}..HEAD", "--"], repo: repo, cap: 1 << 18)
        return GitRangeLists(upstream: upstream, incoming: Self.commits(incoming), outgoing: Self.commits(outgoing))
    }

    static func commits(_ raw: String) -> [GitRangeCommit] {
        raw.split(separator: "\0").compactMap { record in
            let f = record.drop(while: \.isNewline).split(separator: "\u{1f}", maxSplits: 3, omittingEmptySubsequences: false).map(String.init)
            guard f.count == 4, let t = TimeInterval(f[2]) else { return nil }
            return GitRangeCommit(hash: f[0], author: f[1], time: Date(timeIntervalSince1970: t), subject: f[3])
        }
    }

    public func blob(repo: String, rev: String, path: String, cap: Int) async throws -> Data {
        guard rev.first?.isHexDigit == true else { throw GitError.invalidName }
        let r = try await exec(["cat-file", "blob", "\(rev):\(path)"], repo: repo, cap: cap + 1, input: nil, limit: 20)
        guard r.code == 0 else { throw GitError.failed(r.code) }
        return r.out
    }
}
