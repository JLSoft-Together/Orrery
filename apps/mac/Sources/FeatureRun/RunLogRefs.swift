import SwiftUI
import OrreryBridge
import OrreryUI

public enum ProjectPath {
    static func under(_ path: String, _ root: String) -> String? {
        path.hasPrefix(root + "/") ? String(path.dropFirst(root.count + 1)) : nil
    }

    public static func inside(_ path: String, root: String) -> String? {
        guard path.hasPrefix("/"), root.hasPrefix("/"), root.count > 1 else { return nil }
        func clean(_ p: String) -> String { URL(fileURLWithPath: p).standardizedFileURL.path }
        func real(_ p: String) -> String { URL(fileURLWithPath: p).standardizedFileURL.resolvingSymlinksInPath().path }
        let base = clean(root)
        let target = real(path)
        guard let rest = under(target, real(base)) else { return nil }
        let plain = clean(path)
        return under(plain, base) != nil ? plain : base + "/" + rest
    }
}

public struct LogRef: Equatable, Sendable, Identifiable {
    public static let cap = 50
    static let lineMax = 2000
    static let shown = 8

    public var path: String
    public var line: Int
    public var text: String
    public var id: String { "\(path):\(line)" }

    public static func add(_ lines: [String], root: String, into out: inout [LogRef]) {
        for text in lines {
            guard out.count < cap else { return }
            let clipped = String(text.prefix(lineMax))
            for link in TermLinksBridge.find(clipped, cwd: root) {
                guard out.count < cap, case .file(let path, let line, _) = link.target, let line, line >= 1,
                      let safe = ProjectPath.inside(path, root: root), FileManager.default.fileExists(atPath: safe),
                      !out.contains(where: { $0.path == safe && $0.line == line }) else { continue }
                out.append(LogRef(path: safe, line: line, text: clipped.trimmingCharacters(in: .whitespaces)))
            }
        }
    }
}

struct LogRefBar: View {
    let refs: [LogRef]
    let root: String
    let open: (String, Int) -> Void
    @State private var expanded = false

    var body: some View {
        Card(spacing: Space.xs) {
            HStack(spacing: Space.md) {
                KitIcon(.file, tone: .secondary)
                KitText(L.f("m12.run.refs", refs.count), .bodyStrong)
                    .frame(maxWidth: .infinity, alignment: .leading)
                if refs.count > LogRef.shown {
                    KitButton(L.s(expanded ? "m5.problems.less" : "m5.problems.all"), icon: .chevronDown) { expanded.toggle() }
                }
            }
            ForEach(expanded ? refs : Array(refs.prefix(LogRef.shown))) { r in
                let name = "\(ProjectPath.under(r.path, URL(fileURLWithPath: root).standardizedFileURL.path) ?? r.path):\(r.line)"
                Button { open(r.path, r.line) } label: {
                    HStack(spacing: Space.md) {
                        KitText(name, .small, tone: .accent, truncation: .middle)
                        KitText(r.text, .small, tone: .secondary, truncation: .tail)
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                    .frame(height: Size.row)
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel(name + ", " + r.text)
            }
        }
    }
}
