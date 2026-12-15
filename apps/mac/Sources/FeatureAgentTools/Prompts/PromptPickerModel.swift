import Foundation
import Observation

public struct PromptInsertion: Sendable, Equatable {
    public var text: String
    public var missing: [String]
}

@MainActor
@Observable
public final class PromptPickerModel {
    public var query = "" {
        didSet { if query != oldValue { selected = 0 } }
    }
    public private(set) var selected = 0
    public let vars: PromptVars
    @ObservationIgnored let store: PromptStore

    public init(store: PromptStore, vars: PromptVars) {
        self.store = store
        self.vars = vars
    }

    public var rows: [Prompt] { store.prompts(cwd: vars.cwd, query: query) }

    public func move(_ delta: Int) {
        let n = rows.count
        guard n > 0 else { return }
        selected = ((selected + delta) % n + n) % n
    }

    public func select(_ i: Int) { selected = i }

    public var current: Prompt? {
        let r = rows
        return r.indices.contains(selected) ? r[selected] : nil
    }

    public func insertion(for prompt: Prompt? = nil) -> PromptInsertion? {
        guard let p = prompt ?? current else { return nil }
        let (text, missing) = PromptRules.expandVars(p.body, vars)
        return PromptInsertion(text: text, missing: missing)
    }

    public func isDesktopOnly(_ p: Prompt) -> Bool { PromptRules.looksSecret(p.body) }
}
