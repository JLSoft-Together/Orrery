import OrreryBridge
import Foundation

extension RunModel {
    public func problemItems(under root: String) -> [BuildProblem] {
        var out = problems.items(under: root)
        var seen = Set(out.map(Self.problemKey))
        for p in checks.items(under: root) where seen.insert(Self.problemKey(p)).inserted { out.append(p) }
        return out.sorted { ($0.isError ? 0 : 1) < ($1.isError ? 0 : 1) }
    }

    private static func problemKey(_ p: BuildProblem) -> String {
        "\(p.file.lowercased()):\(p.line):\(p.message.trimmingCharacters(in: .whitespaces))"
    }

    public func setTerminalProblems(_ found: [TerminalProblem]) {
        problems.setTerminal(found.map {
            BuildProblem(file: $0.file, line: $0.line, col: $0.col, message: mask($0.message), severity: $0.severity)
        })
    }
}
