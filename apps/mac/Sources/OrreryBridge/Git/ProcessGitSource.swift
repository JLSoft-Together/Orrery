import Foundation

public struct ProcessGitSource: GitSource {
    public static let maxFiles = 2000
    public static let maxDiffBytes = 4 << 20

    let executable: String
    let timeout: TimeInterval

    public init(executable: String = "/usr/bin/git", timeout: TimeInterval = 10) {
        self.executable = executable
        self.timeout = timeout
    }

    public func status(repo: String) async throws -> [GitFileChange] {
        let out = try await run(Self.statusArgs, repo: repo, cap: 1 << 20)
        return Array(GitParse.status(porcelainZ: out).prefix(Self.maxFiles))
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

    func topLevel(_ repo: String) async throws -> String {
        let out = try await run(Self.topLevelArgs, repo: repo, cap: 1 << 12).trimmingCharacters(in: .whitespacesAndNewlines)
        return out.isEmpty ? repo : out
    }

    public func worktrees(repo: String) async throws -> [GitWorktree] {
        GitParse.worktrees(porcelain: try await run(Self.worktreeArgs, repo: repo, cap: 1 << 18))
    }

    static let statusArgs = ["status", "--porcelain=v1", "-z", "--untracked-files=all"]
    static let worktreeArgs = ["worktree", "list", "--porcelain"]
    static let topLevelArgs = ["rev-parse", "--show-toplevel"]

    static func diffArgs(_ change: GitFileChange) -> [String] {
        let base = ["diff", "--no-color", "--no-ext-diff", "--no-textconv"]
        if change.kind == .untracked { return base + ["--no-index", "--", "/dev/null", change.path] }
        return base + ["HEAD", "--", change.path] + (change.oldPath.map { [$0] } ?? [])
    }

    static let environment: [String: String] = {
        var env = ProcessInfo.processInfo.environment
        env["GIT_OPTIONAL_LOCKS"] = "0"
        env["GIT_TERMINAL_PROMPT"] = "0"
        env["GIT_PAGER"] = "cat"
        env["LC_ALL"] = "C"
        return env
    }()

    func run(_ args: [String], repo: String, ok: Set<Int32> = [0], cap: Int) async throws -> String {
        let exe = executable
        let limit = timeout
        guard FileManager.default.isExecutableFile(atPath: exe) else { throw GitError.unavailable }
        var isDir: ObjCBool = false
        guard FileManager.default.fileExists(atPath: repo, isDirectory: &isDir), isDir.boolValue else { throw GitError.notRepository }
        let (code, data) = try await withCheckedThrowingContinuation { (cont: CheckedContinuation<(Int32, Data), any Error>) in
            DispatchQueue.global(qos: .utility).async {
                cont.resume(with: Result { try Self.execute(exe, ["-C", repo] + args, timeout: limit, cap: cap) })
            }
        }
        if code == 128 { throw GitError.notRepository }
        guard ok.contains(code) else { throw GitError.failed(code) }
        return String(decoding: data, as: UTF8.self)
    }

    static func execute(_ exe: String, _ args: [String], timeout: TimeInterval, cap: Int) throws -> (Int32, Data) {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: exe)
        p.arguments = args
        p.environment = environment
        let out = Pipe()
        p.standardOutput = out
        p.standardError = FileHandle.nullDevice
        p.standardInput = FileHandle.nullDevice
        try p.run()
        let expired = DispatchWorkItem { if p.isRunning { p.terminate() } }
        DispatchQueue.global(qos: .utility).asyncAfter(deadline: .now() + timeout, execute: expired)
        var data = Data()
        let handle = out.fileHandleForReading
        while true {
            let chunk = handle.readData(ofLength: 1 << 16)
            if chunk.isEmpty { break }
            if data.count < cap { data.append(chunk.prefix(cap - data.count)) }
        }
        p.waitUntilExit()
        expired.cancel()
        if p.terminationReason == .uncaughtSignal { throw GitError.timedOut }
        return (p.terminationStatus, data)
    }
}
