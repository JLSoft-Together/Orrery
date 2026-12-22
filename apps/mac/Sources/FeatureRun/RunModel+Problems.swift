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
}
