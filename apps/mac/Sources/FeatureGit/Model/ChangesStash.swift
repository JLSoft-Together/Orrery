import Foundation
import OrreryBridge
import OrreryUI

public struct StashAsk: Sendable, Equatable {
    public var name: String
    public var branch: String?
    public var hasUntracked: Bool
    public var untracked = false
}

public enum StashName {
    public static let maxLength = 200

    public static func make(branch: String?, now: Date, calendar: Calendar = .current) -> String {
        let c = calendar.dateComponents([.year, .month, .day, .hour, .minute], from: now)
        let stamp = String(format: "%04d-%02d-%02d %02d:%02d", c.year ?? 0, c.month ?? 0, c.day ?? 0, c.hour ?? 0, c.minute ?? 0)
        let head = (branch?.isEmpty == false ? branch : nil) ?? "HEAD"
        return head + " " + stamp
    }

    public static func clean(_ raw: String) -> String {
        let one = raw.replacingOccurrences(of: "\n", with: " ").trimmingCharacters(in: .whitespacesAndNewlines)
        return String(one.prefix(maxLength))
    }
}

extension ChangesModel {
    public var canStash: Bool { !busy && !files.isEmpty }

    public func requestStash(now: Date = Date()) {
        guard canStash else { return }
        stashAsk = StashAsk(
            name: StashName.make(branch: currentBranch, now: now), branch: currentBranch,
            hasUntracked: files.contains { $0.kind == .untracked }
        )
    }

    public func cancelStash() {
        stashAsk = nil
    }

    public func submitStash() async {
        guard let ask = stashAsk, !busy else { return }
        stashAsk = nil
        if await blockedByUnsaved(nil) { return }
        let name = StashName.clean(ask.name)
        let untracked = ask.untracked && ask.hasUntracked
        let done: Void? = await write { try await self.git.stash(repo: self.repo, name: name, includeUntracked: untracked) }
        if done != nil {
            note = GitNote(text: L.s("git.stash.done"), error: false)
        } else if note?.text == "nothing" {
            note = GitNote(text: L.s("git.stash.nothing"), error: true)
        }
    }
}
