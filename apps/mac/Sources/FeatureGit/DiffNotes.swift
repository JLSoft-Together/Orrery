import SwiftUI
import OrreryBridge
import OrreryUI

public enum DiffNotesPrompt {
    public static let fileLevel = 0

    public static func markFileLevel(_ text: String, label: String) -> String {
        guard let re = try? NSRegularExpression(pattern: #"^(\d+\. \S.*?):0( \(|$)"#, options: .anchorsMatchLines) else { return text }
        let range = NSRange(text.startIndex..., in: text)
        return re.stringByReplacingMatches(in: text, range: range, withTemplate: "$1" + NSRegularExpression.escapedTemplate(for: " " + label) + "$2")
    }

    public static func inputs(_ items: [DiffComment]) -> [DiffNoteInput] {
        items.enumerated().compactMap { i, c in
            guard !c.text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { return nil }
            let line = c.startLine ?? DiffNotesPrompt.fileLevel
            let text = c.startLine.flatMap { _ in c.endLine }.map { $0 > line ? L.f("comments.prompt.range", line, $0) + " " + c.text : c.text } ?? c.text
            return DiffNoteInput(id: c.id, path: c.path, removed: c.removed ?? false, line: line, code: c.snippet.joined(separator: "\n"), text: text, at: Double(i))
        }
    }

    public static func build(_ items: [DiffComment], repo: String) -> (text: String, included: Int) {
        let name = Format.lastPathComponent(repo) ?? repo
        let notes = inputs(items)
        let out = DiffNotesCore.prompt(notes, head: L.f("comments.prompt.head", name), removed: L.s("comments.prompt.removed"), more: L.s("comments.prompt.more"))
        return (markFileLevel(out.text, label: L.s("comments.prompt.file")), out.text.isEmpty ? 0 : notes.count - out.omitted)
    }
}

struct DiffNotesList: View {
    let model: CommentsModel
    let onOpen: (String) -> Void
    @State private var open = false

    var body: some View {
        if !model.items.isEmpty {
            VStack(spacing: 0) {
                HStack(spacing: Space.sm) {
                    KitIcon(.comment, size: .sm, tone: .accent)
                    KitText(L.f("comments.count", model.items.count), .smallStrong)
                    Spacer(minLength: Space.sm)
                    IconButton(open ? .chevronUp : .chevronDown, label: L.s(open ? "comments.list.hide" : "comments.list.show"), size: .sm, id: "diff.notes.toggle") { open.toggle() }
                }
                .padding(.horizontal, Space.lg)
                .frame(height: Size.paneHead)
                if open {
                    ScrollView {
                        VStack(alignment: .leading, spacing: Space.xs) {
                            ForEach(model.items) { c in
                                Button { onOpen(c.path) } label: { CommentCard(comment: c) { model.remove(c.id) }.contentShape(Rectangle()) }
                                    .buttonStyle(.plain)
                                    .accessibilityIdentifier("diff.notes.row.\(c.id)")
                            }
                        }
                        .padding(.horizontal, Space.md)
                        .padding(.vertical, Space.xs)
                    }
                    .frame(maxHeight: Size.splitComments)
                }
            }
            .hairline(.bottom)
            .accessibilityIdentifier("diff.notes.list")
        }
    }
}
