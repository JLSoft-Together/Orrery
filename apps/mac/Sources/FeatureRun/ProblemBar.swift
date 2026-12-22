import SwiftUI
import OrreryUI

public struct ProblemBar: View {
    public static let shown = 8

    let items: [BuildProblem]
    let root: String
    let open: (String, Int) -> Void
    let clear: () -> Void
    let limit: Int
    @State private var expanded = false

    public init(items: [BuildProblem], root: String, limit: Int = ProblemBar.shown, open: @escaping (String, Int) -> Void, clear: @escaping () -> Void) {
        self.items = items
        self.root = root
        self.limit = limit
        self.open = open
        self.clear = clear
    }

    private var errors: Int { items.filter(\.isError).count }

    public var body: some View {
        Card(spacing: Space.xs) {
            HStack(spacing: Space.md) {
                KitIcon(errors > 0 ? .error : .waiting, tone: .status(errors > 0 ? .error : .waiting))
                KitText(L.f("m5.problems.summary", errors, items.count - errors), .bodyStrong)
                    .frame(maxWidth: .infinity, alignment: .leading)
                if items.count > limit {
                    KitButton(L.s(expanded ? "m5.problems.less" : "m5.problems.all"), icon: .chevronDown) { expanded.toggle() }
                }
                IconButton(.close, label: L.s("m5.problems.clear"), action: clear)
            }
            ForEach(expanded ? items : Array(items.prefix(limit))) { p in
                Button { open(p.file, p.line) } label: {
                    HStack(spacing: Space.md) {
                        KitIcon(p.isError ? .error : .waiting, size: .sm, tone: .status(p.isError ? .error : .waiting))
                        KitText("\(relative(p.file)):\(p.line)", .small, tone: .accent, truncation: .middle)
                        KitText(p.message, .small, tone: .secondary, truncation: .tail)
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                    .frame(height: Size.row)
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .disabled(ProjectPath.inside(p.file, root: root) == nil)
                .help(ProjectPath.inside(p.file, root: root) == nil ? L.s("m12.problems.outside") : p.file)
                .accessibilityLabel([L.s(p.isError ? "m5.problems.error" : "m5.problems.warning"), "\(relative(p.file)):\(p.line)", p.message].joined(separator: ", "))
            }
        }
    }

    private func relative(_ path: String) -> String {
        let base = root.hasSuffix("/") ? root : root + "/"
        return path.hasPrefix(base) ? String(path.dropFirst(base.count)) : path
    }
}
