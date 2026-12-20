import Foundation
import OrreryBridge

public enum ResumeProvider {
    static let claudeMarks = ["opus", "sonnet", "haiku", "fable"]
    static let codexPrefixes = ["gpt", "o3", "o4", "codex"]

    public static func infer(model: String?) -> Provider? {
        guard let name = model?.trimmingCharacters(in: .whitespaces).lowercased(), !name.isEmpty else { return nil }
        if name.hasPrefix("claude") || claudeMarks.contains(where: name.contains) { return .claude }
        if codexPrefixes.contains(where: name.hasPrefix) { return .codex }
        return nil
    }

    public static func resolve(live: Provider?, recorded: Provider? = nil, model: String?) -> Provider? {
        if let live { return live == .claude || live == .codex ? live : nil }
        if let recorded { return recorded == .claude || recorded == .codex ? recorded : nil }
        return infer(model: model)
    }
}
