import Foundation

public struct RepoLocation: Sendable, Equatable {
    public let top: String
    public let gitDir: String
    public let commonDir: String

    public init(top: String, gitDir: String, commonDir: String) {
        self.top = top
        self.gitDir = gitDir
        self.commonDir = commonDir
    }

    public var watchPaths: [String] {
        var out = [top]
        for p in [gitDir, commonDir] where !out.contains(where: { Self.inside(p, $0) }) {
            out.removeAll { $0 != top && Self.inside($0, p) }
            out.append(p)
        }
        return out
    }

    static func inside(_ path: String, _ base: String) -> Bool {
        path == base || path.hasPrefix(base.hasSuffix("/") ? base : base + "/")
    }

    static let revParseArgs = ["rev-parse", "--show-toplevel", "--absolute-git-dir", "--git-common-dir"]

    public static func resolve(_ root: String, git: String = "/usr/bin/git", home: String = NSHomeDirectory()) -> RepoLocation? {
        var isDir: ObjCBool = false
        guard !root.isEmpty, FileManager.default.fileExists(atPath: root, isDirectory: &isDir), isDir.boolValue,
              FileManager.default.isExecutableFile(atPath: git) else { return nil }
        guard let run = try? ProcessGitSource.executeFull(git, ["-C", root] + revParseArgs, timeout: 5, cap: 1 << 14, input: nil),
              run.code == 0 else { return nil }
        let lines = String(decoding: run.out, as: UTF8.self).split(separator: "\n").map(String.init)
        guard lines.count >= 3 else { return nil }
        let common = lines[2].hasPrefix("/") ? lines[2] : (root as NSString).appendingPathComponent(lines[2])
        guard let top = real(lines[0]), let gitDir = real(lines[1]), let commonDir = real(common) else { return nil }
        if top == "/" || top == real(home) { return nil }
        return RepoLocation(top: top, gitDir: gitDir, commonDir: commonDir)
    }

    static func real(_ path: String) -> String? {
        guard let r = realpath(path, nil) else { return nil }
        defer { free(r) }
        return String(cString: r)
    }
}
