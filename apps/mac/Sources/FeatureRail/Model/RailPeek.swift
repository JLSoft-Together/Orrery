import Foundation
import OrreryBridge

public struct RailPeek: Equatable, Sendable {
    public var ref: SessionRef
    public var title: String
    public var provider: Provider
    public var status: SessionStatus
    public var detail: String?
    public var detailSince: String?
    public var question: String?
    public var project: String
    public var branch: String?
    public var model: String?
    public var note: String?
    public var snoozedUntil: Date?
    public var lines: [String]
    public var subagents: Int
}

public enum RailPeekBuilder {
    public static let clipLength = 120
    public static let noteLength = 240
    public static let lineCount = 4

    public static func build(ref: SessionRef, inputs: [RailMachineInput], now: Date) -> RailPeek? {
        guard let state = inputs.first(where: { $0.info.id == ref.machine })?.state, let t = state.terminals[ref.id] else { return nil }
        let agents = state.agents(of: t.id)
        let main = agents.first { $0.role == .main }
        let events = state.activity(of: t.id)
        let tool = events.last { !($0.data?.tool ?? "").isEmpty }
        let waiting = t.status == .waiting
        var detail: String?
        var detailSince: String?
        if waiting, let reason = nonEmpty(t.waitingFor) {
            detail = clip(mask(reason))
            detailSince = t.statusSince
        } else if let tool {
            detail = clip(mask(tool.data?.tool ?? ""))
            detailSince = tool.at
        }
        var question: String?
        if waiting, let q = events.last(where: { nonEmpty($0.data?.waitingFor) != nil })?.data?.waitingFor {
            let text = clip(mask(q))
            question = text == detail ? nil : text
        }
        let snoozed = SnoozeRules.isSnoozed(t, in: state.snoozes, now: now)
        let lines = events.compactMap { e -> String? in
            guard let text = nonEmpty(e.data?.title) ?? nonEmpty(e.data?.tool) ?? nonEmpty(e.data?.description) else { return nil }
            return clip(mask(text))
        }
        return RailPeek(
            ref: ref, title: t.displayName, provider: t.provider ?? main?.provider ?? .claude, status: t.status,
            detail: detail, detailSince: detailSince, question: question,
            project: WorktreeResolver.resolve(t.cwd, fallback: t.displayName).projectName,
            branch: nonEmpty(t.gitBranch), model: Format.shortModel(main?.model),
            note: nonEmpty(t.note).map { String($0.prefix(noteLength)) },
            snoozedUntil: snoozed ? state.snoozes[t.id]?.untilDate : nil,
            lines: Array(lines.suffix(lineCount)),
            subagents: agents.filter { $0.role == .subagent }.count
        )
    }

    public static func clip(_ text: String, max: Int = clipLength) -> String {
        text.count > max ? String(text.prefix(max)) + "…" : text
    }

    public static func mask(_ text: String) -> String {
        var out = ""
        var run = ""
        func flush() {
            guard !run.isEmpty else { return }
            out += isSecret(run) ? "•••" : run
            run = ""
        }
        for ch in text {
            if isTokenChar(ch) {
                run.append(ch)
            } else {
                flush()
                out.append(ch)
            }
        }
        flush()
        return out
    }

    static func isTokenChar(_ c: Character) -> Bool {
        c.isASCII && (c.isLetter || c.isNumber || c == "_" || c == "-" || c == "+" || c == "=")
    }

    static let secretPrefixes = ["sk-", "ghp_", "gho_", "ghs_", "ghu_", "ghr_", "github_pat_", "xox", "AKIA"]

    static func isSecret(_ run: String) -> Bool {
        if run.count >= 32 { return true }
        return run.count >= 10 && secretPrefixes.contains { run.hasPrefix($0) }
    }

    static func nonEmpty(_ s: String?) -> String? {
        guard let s, !s.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { return nil }
        return s
    }
}
