import Foundation

public enum PaletteFiles {
    public static let indexMax = 20_000
    static let skip: Set<String> = [".git", "node_modules", "target", "build", "dist", ".gradle", ".dart_tool", ".idea", "Pods", ".next", "out", "DerivedData", ".venv", "__pycache__"]

    public static func walk(root: String, max: Int = indexMax) -> (files: [String], cut: Bool) {
        let base = URL(fileURLWithPath: root).resolvingSymlinksInPath()
        let keys: [URLResourceKey] = [.isDirectoryKey, .isSymbolicLinkKey]
        guard let en = FileManager.default.enumerator(at: base, includingPropertiesForKeys: keys, options: [.skipsPackageDescendants]) else { return ([], false) }
        var out: [String] = []
        let prefix = base.path.hasSuffix("/") ? base.path : base.path + "/"
        for case let url as URL in en {
            let values = try? url.resourceValues(forKeys: Set(keys))
            if values?.isSymbolicLink == true {
                en.skipDescendants()
                continue
            }
            if values?.isDirectory == true {
                if skip.contains(url.lastPathComponent) { en.skipDescendants() }
                continue
            }
            if out.count >= max { return (out, true) }
            let p = url.path
            out.append(p.hasPrefix(prefix) ? String(p.dropFirst(prefix.count)) : p)
        }
        return (out, false)
    }
}
