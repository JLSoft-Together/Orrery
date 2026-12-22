import Foundation
import OrreryBridge
import OrreryUI

public struct BlameState: Equatable, Sendable {
    public var path: String
    public var notes: [CodeNote] = []
    public var loading = true
    public var error: String?
}

enum BlameParse {
    static func notes(_ v: JSONValue, uncommitted: String, now: Date = Date()) -> [CodeNote] {
        let hashes = v["lines"]?.array?.map { $0.string ?? "" } ?? []
        var out: [CodeNote] = []
        out.reserveCapacity(hashes.count)
        var last: (hash: String, tip: String)?
        for (i, hash) in hashes.enumerated() {
            let first = i == 0 || hashes[i - 1] != hash
            let commit = hash.isEmpty || hash.allSatisfy({ $0 == "0" }) ? nil : v["commits"]?[hash]
            guard let commit, let author = commit["author"]?.string else {
                out.append(CodeNote(text: first ? uncommitted : "", tip: uncommitted))
                continue
            }
            let time = commit["time"]?.number ?? 0
            let date = Date(timeIntervalSince1970: time / 1000)
            if last?.hash != hash {
                var tip = String(hash.prefix(8)) + " " + (commit["summary"]?.string ?? "") + "\n" + author
                if time > 0 { tip += ", " + date.formatted(date: .numeric, time: .standard) }
                last = (hash, tip)
            }
            let label = time > 0 ? author + ", " + Format.age(date, now: now) : author
            out.append(CodeNote(text: first ? label : "", tip: last?.tip ?? ""))
        }
        return out
    }

    static func errorKey(_ code: String?) -> String {
        switch code {
        case "untracked": "files.m2b.blame.err.untracked"
        case "not-repo": "files.m2b.blame.err.notRepo"
        case "too-large": "files.m2b.blame.err.tooLarge"
        case "denied": "files.m2b.blame.err.denied"
        default: "files.m2b.blame.err.failed"
        }
    }
}

extension FilesModel {
    public var canBlame: Bool { desk != nil && openPath != nil && viewer == .text && edit == nil && history == nil }

    public func toggleBlame() async {
        if blame != nil {
            blameToken += 1
            blame = nil
            return
        }
        guard canBlame, let path = openPath else { return }
        blame = BlameState(path: path)
        await loadBlame()
    }

    public func loadBlame() async {
        guard let desk, let path = openPath, var state = blame else { return }
        blameToken += 1
        let mine = blameToken
        if state.path != path { state = BlameState(path: path) }
        state.loading = true
        state.error = nil
        blame = state
        let core = CoreRepo(channels: HubChannels(desk.hub), cwd: EntryRules.parent(path))
        var reply = await core.call("ccm:git-blame", [.string(path)], ask: false)
        guard mine == blameToken else { return }
        if case .success(let v) = reply, v["error"]?.string == "cancelled" {
            reply = await core.call("ccm:git-blame", [.string(path)], ask: false)
            guard mine == blameToken else { return }
        }
        guard openPath == path else { return }
        blame?.loading = false
        guard case .success(let v) = reply, v["ok"]?.bool == true else {
            blame?.notes = []
            if case .success(let v) = reply {
                blame?.error = BlameParse.errorKey(v["error"]?.string)
            } else {
                blame?.error = BlameParse.errorKey(nil)
            }
            return
        }
        blame?.notes = BlameParse.notes(v, uncommitted: L.s("files.m2b.blame.uncommitted"))
    }

    func followBlame() {
        guard blame != nil else { return }
        Task { await loadBlame() }
    }
}
