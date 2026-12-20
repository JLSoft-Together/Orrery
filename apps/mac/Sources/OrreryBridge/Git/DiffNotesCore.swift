import Foundation
@preconcurrency import OrreryFFI

public struct DiffNoteInput: Sendable, Equatable {
    public var id: String
    public var path: String
    public var removed: Bool
    public var line: Int
    public var code: String
    public var text: String
    public var at: Double

    public init(id: String, path: String, removed: Bool, line: Int, code: String, text: String, at: Double) {
        self.id = id
        self.path = path
        self.removed = removed
        self.line = line
        self.code = code
        self.text = text
        self.at = at
    }
}

public enum DiffNotesCore {
    public static var maxNotes: Int { Int(gitDiffNotesLimits().maxNotes) }
    public static var maxChars: Int { Int(gitDiffNotesLimits().maxChars) }

    public static func prompt(_ notes: [DiffNoteInput], head: String, removed: String, more: String, home: String = NSHomeDirectory()) -> (text: String, omitted: Int) {
        let dtos = notes.map { DiffNoteDto(id: $0.id, path: $0.path, removed: $0.removed, line: Int64($0.line), code: $0.code, text: $0.text, at: $0.at) }
        let out = gitDiffNotesPrompt(notes: dtos, head: head, removed: removed, more: more, home: home, platform: "macos")
        return (out.text, Int(out.omitted))
    }
}
