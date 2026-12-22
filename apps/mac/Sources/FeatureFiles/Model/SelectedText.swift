import AppKit

@MainActor
public enum SelectedText {
    public static func of(_ responder: NSResponder?) -> String? {
        guard let requestor = responder?.validRequestor(forSendType: .string, returnType: nil) as? any NSServicesMenuRequestor else { return nil }
        let board = NSPasteboard.withUniqueName()
        defer { board.releaseGlobally() }
        guard requestor.writeSelection?(to: board, types: [.string]) == true else { return nil }
        return board.string(forType: .string)
    }

    static func word(_ selection: String?) -> String? {
        guard let text = selection?.trimmingCharacters(in: .whitespacesAndNewlines), !text.isEmpty else { return nil }
        return CodeOutline.word(in: text, at: 0) == text ? text : nil
    }
}
