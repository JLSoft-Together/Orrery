import Foundation
import OrreryBridge

public enum PromptTransfer {
    public static let format = "orrery-saved-prompts"

    public static func exportText(_ items: [Prompt], at: Date = Date()) -> String {
        let rows: [JSONValue] = items.map { .object(["title": .string($0.title), "body": .string($0.body), "scope": .string($0.scope)]) }
        let file: JSONValue = .object([
            "format": .string(format), "version": .number(1), "exportedAt": .string(ISO8601DateFormatter().string(from: at)), "prompts": .array(rows),
        ])
        return file.jsonText
    }

    public static func parse(_ data: JSONValue) -> (drafts: [PromptDraft], skipped: Int)? {
        guard let list = data.array ?? data["prompts"]?.array ?? data["items"]?.array else { return nil }
        var drafts: [PromptDraft] = []
        var skipped = 0
        for row in list {
            let draft = PromptDraft(
                title: (row["title"]?.string ?? "").trimmingCharacters(in: .whitespacesAndNewlines),
                body: row["body"]?.string ?? "",
                scope: row["scope"]?.string ?? PromptRules.scopeAll
            )
            if PromptRules.fits(draft) != nil || drafts.count >= PromptRules.maxItems {
                skipped += 1
            } else {
                drafts.append(PromptRules.clean(draft))
            }
        }
        return (drafts, skipped)
    }
}
