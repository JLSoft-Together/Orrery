import Foundation

public struct ProcessGitSource: GitSource {
    public static let maxFiles = 2000
    public static let maxDiffBytes = 4 << 20

    let executable: String
    let timeout: TimeInterval
    let trash: @Sendable (URL) throws -> Void

    public init(executable: String = "/usr/bin/git", timeout: TimeInterval = 10, trash: @escaping @Sendable (URL) throws -> Void = { try FileManager.default.trashItem(at: $0, resultingItemURL: nil) }) {
        self.executable = executable
        self.timeout = timeout
        self.trash = trash
    }

    public func status(repo: String) async throws -> [GitFileChange] {
        let out = try await run(Self.statusArgs, repo: repo, cap: 1 << 20)
        return Array(GitParse.status(porcelainZ: out).prefix(Self.maxFiles))
    }

    public func numstat(repo: String) async throws -> [String: GitNumstat] {
        GitParse.numstat(z: try await run(Self.numstatArgs, repo: repo, cap: 1 << 20))
    }

    public func diff(repo: String, change: GitFileChange) async throws -> String {
        let top = try await topLevel(repo)
        let args = Self.diffArgs(change)
        do {
            return try await run(args, repo: top, ok: change.kind == .untracked ? [0, 1] : [0], cap: Self.maxDiffBytes)
        } catch GitError.failed(_) where change.kind != .untracked {
            return try await run(args.filter { $0 != "HEAD" }, repo: top, cap: Self.maxDiffBytes)
        }
    }

    public func diff(repo: String, change: GitFileChange, side: GitDiffSide) async throws -> String {
        let top = try await topLevel(repo)
        return try await run(Self.diffArgs(change, side: side), repo: top, ok: change.kind == .untracked ? [0, 1] : [0], cap: Self.maxDiffBytes)
    }

    func topLevel(_ repo: String) async throws -> String {
        let out = try await run(Self.topLevelArgs, repo: repo, cap: 1 << 12).trimmingCharacters(in: .whitespacesAndNewlines)
        return out.isEmpty ? repo : out
    }

    public func worktrees(repo: String) async throws -> [GitWorktree] {
        GitParse.worktrees(porcelain: try await run(Self.worktreeArgs, repo: repo, cap: 1 << 18))
    }

    public func branches(repo: String) async throws -> [GitBranch] {
        GitParse.branches(try await run(Self.branchArgs, repo: repo, cap: 1 << 18))
    }

    static let statusArgs = ["status", "--porcelain=v1", "-z", "--untracked-files=all"]
    static let numstatArgs = ["diff", "HEAD", "--numstat", "-z", "--no-renames", "--no-color", "--no-ext-diff", "--no-textconv"]
    static let worktreeArgs = ["worktree", "list", "--porcelain"]
    static let topLevelArgs = ["rev-parse", "--show-toplevel"]
    static let branchArgs = ["branch", "--list", "--no-color", "--format=%(if)%(HEAD)%(then)*%(else) %(end)%(refname:short)"]
    static let readCommands: Set<String> = ["status", "diff", "worktree", "rev-parse", "branch"]

    static func diffArgs(_ change: GitFileChange) -> [String] {
        let base = ["diff", "--no-color", "--no-ext-diff", "--no-textconv"]
        if change.kind == .untracked { return base + ["--no-index", "--", "/dev/null", change.path] }
        return base + ["HEAD", "--", change.path] + (change.oldPath.map { [$0] } ?? [])
    }

    static func diffArgs(_ change: GitFileChange, side: GitDiffSide) -> [String] {
        let base = ["diff", "--no-color", "--no-ext-diff", "--no-textconv"]
        if change.kind == .untracked { return side == .unstaged ? base + ["--no-index", "--", "/dev/null", change.path] : base + ["--cached", "--", change.path] }
        let paths = ["--", change.path] + (change.oldPath.map { [$0] } ?? [])
        return side == .staged ? base + ["--cached"] + paths : base + paths
    }

    static let environment: [String: String] = {
        var env = ProcessInfo.processInfo.environment
        env["GIT_OPTIONAL_LOCKS"] = "0"
        env["GIT_TERMINAL_PROMPT"] = "0"
        env["GIT_PAGER"] = "cat"
        env["GIT_EDITOR"] = "true"
        env["LC_ALL"] = "C"
        return env
    }()

    func run(_ args: [String], repo: String, ok: Set<Int32> = [0], cap: Int) async throws -> String {
        let r = try await exec(args, repo: repo, cap: cap, input: nil, limit: timeout)
        if r.code == 128 { throw GitError.notRepository }
        guard ok.contains(r.code) else { throw GitError.failed(r.code) }
        return String(decoding: r.out, as: UTF8.self)
    }

    func exec(_ args: [String], repo: String, cap: Int, input: Data?, limit: TimeInterval) async throws -> GitRun {
        let exe = executable
        guard FileManager.default.isExecutableFile(atPath: exe) else { throw GitError.unavailable }
        var isDir: ObjCBool = false
        guard FileManager.default.fileExists(atPath: repo, isDirectory: &isDir), isDir.boolValue else { throw GitError.notRepository }
        return try await withCheckedThrowingContinuation { (cont: CheckedContinuation<GitRun, any Error>) in
            DispatchQueue.global(qos: .utility).async {
                cont.resume(with: Result { try Self.executeFull(exe, ["-C", repo] + args, timeout: limit, cap: cap, input: input) })
            }
        }
    }

    static func execute(_ exe: String, _ args: [String], timeout: TimeInterval, cap: Int) throws -> (Int32, Data) {
        let r = try executeFull(exe, args, timeout: timeout, cap: cap, input: nil)
        return (r.code, r.out)
    }

    static func executeFull(_ exe: String, _ args: [String], timeout: TimeInterval, cap: Int, input: Data?) throws -> GitRun {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: exe)
        p.arguments = args
        p.environment = environment
        let out = Pipe()
        let err = Pipe()
        let inPipe = input == nil ? nil : Pipe()
        p.standardOutput = out
        p.standardError = err
        p.standardInput = inPipe ?? FileHandle.nullDevice
        try p.run()
        let expired = DispatchWorkItem { if p.isRunning { p.terminate() } }
        DispatchQueue.global(qos: .utility).asyncAfter(deadline: .now() + timeout, execute: expired)
        let errBox = ErrBox()
        let group = DispatchGroup()
        group.enter()
        DispatchQueue.global(qos: .utility).async {
            errBox.data = err.fileHandleForReading.readDataToEndOfFile().prefix(1 << 12)
            group.leave()
        }
        if let inPipe, let input {
            DispatchQueue.global(qos: .utility).async {
                try? inPipe.fileHandleForWriting.write(contentsOf: input)
                try? inPipe.fileHandleForWriting.close()
            }
        }
        var data = Data()
        let handle = out.fileHandleForReading
        while true {
            let chunk = handle.readData(ofLength: 1 << 16)
            if chunk.isEmpty { break }
            if data.count < cap { data.append(chunk.prefix(cap - data.count)) }
        }
        p.waitUntilExit()
        group.wait()
        expired.cancel()
        if p.terminationReason == .uncaughtSignal { throw GitError.timedOut }
        return GitRun(code: p.terminationStatus, out: data, err: String(decoding: errBox.data, as: UTF8.self))
    }
}

struct GitRun: Sendable {
    var code: Int32
    var out: Data
    var err: String
}

final class ErrBox: @unchecked Sendable {
    var data = Data()
}
