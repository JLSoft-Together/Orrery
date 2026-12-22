import Foundation

public enum DupMode: Sendable, Equatable {
    case both, overwrite, skip
}

public struct PromptImport: Sendable, Equatable {
    public struct Step: Sendable, Equatable {
        public var draft: PromptDraft?
        public var replace: String?
    }

    public var drafts: [PromptDraft]
    public var skipped: Int

    private func key(_ draft: PromptDraft) -> String { PromptRules.titleKey(draft.title) }

    public func twins(in items: [Prompt]) -> Int {
        var seen: Set<String> = []
        return drafts.filter { !seen.insert(key($0)).inserted || PromptRules.twin($0.title, in: items) != nil }.count
    }

    public func steps(in items: [Prompt], mode: DupMode) -> [Step] {
        var last: [String: Int] = [:]
        for (i, draft) in drafts.enumerated() { last[key(draft)] = i }
        var seen: Set<String> = []
        return drafts.enumerated().map { i, draft in
            let twin = PromptRules.twin(draft.title, in: items)
            let repeated = !seen.insert(key(draft)).inserted
            switch mode {
            case .both: return Step(draft: draft)
            case .skip: return twin == nil && !repeated ? Step(draft: draft) : Step()
            case .overwrite: return last[key(draft)] == i ? Step(draft: draft, replace: twin?.id) : Step()
            }
        }
    }
}

extension PromptRules {
    static func titleKey(_ title: String) -> String {
        title.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
    }

    public static func twin(_ title: String, in items: [Prompt]) -> Prompt? {
        let key = titleKey(title)
        return items.first { titleKey($0.title) == key }
    }
}
