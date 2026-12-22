import Foundation
import OrreryBridge

public enum DraftRefusal: Sendable, Equatable {
    case secret, tooLarge

    var key: String { self == .secret ? "files.draft.off.secret" : "files.draft.off.large" }
}

final class DraftJob {
    static let write = "ccm:draft-write"
    static let delete = "ccm:draft-delete"

    let channel: String
    let owner: String
    let args: [String: JSONValue]
    var then: DraftJob?
    var done: [(Bool) -> Void] = []
    var refused: ((DraftRefusal?) -> Void)?

    init(_ channel: String, owner: String, args: [String: JSONValue]) {
        self.channel = channel
        self.owner = owner
        self.args = args
    }

    static func drop(_ path: String, _ owner: String, _ seq: UInt64) -> DraftJob {
        DraftJob(delete, owner: owner, args: ["path": .string(path), "owner": .string(owner), "seq": .number(Double(seq))])
    }
}

@MainActor
final class DraftQueue {
    static let movedSeq = UInt64.max >> 12

    let hub: ChannelHub
    var liveOwners: () -> [String] = { [] }
    private var pending: [String: [DraftJob]] = [:]
    private var running: Set<String> = []
    private var gone: Set<String> = []
    private var last: UInt64 = 0

    init(hub: ChannelHub) {
        self.hub = hub
    }

    nonisolated static func newOwner() -> String { String(format: "%016llx", UInt64.random(in: .min ... .max)) }

    var isIdle: Bool { pending.isEmpty && running.isEmpty }

    func tick() -> UInt64 {
        last += 1
        return last
    }

    func live() -> [JSONValue] { liveOwners().map { .string($0) } }

    func offerable(_ owner: String) -> Bool { !gone.contains(owner) && !liveOwners().contains(owner) }

    func claim(_ owner: String) { gone.insert(owner) }

    func writeJob(_ owner: String, _ args: [String: JSONValue]) -> DraftJob {
        var all = args
        all["owner"] = .string(owner)
        all["seq"] = .number(Double(tick()))
        all["live"] = .array(live())
        gone.remove(owner)
        return DraftJob(DraftJob.write, owner: owner, args: all)
    }

    func deleteJob(_ path: String, _ owner: String) -> DraftJob {
        let seq = tick()
        claim(owner)
        return .drop(path, owner, seq)
    }

    func push(_ job: DraftJob) {
        var list = pending[job.owner] ?? []
        if job.channel == DraftJob.write {
            list.removeAll { older in
                guard older.channel == DraftJob.write else { return false }
                if job.then == nil { job.then = older.then }
                job.done += older.done
                return true
            }
        }
        list.append(job)
        pending[job.owner] = list
        pump(job.owner)
    }

    private func pump(_ owner: String) {
        guard !running.contains(owner), var list = pending[owner], !list.isEmpty else { return }
        let job = list.removeFirst()
        pending[owner] = list.isEmpty ? nil : list
        running.insert(owner)
        Task {
            let ok = await run(job)
            running.remove(owner)
            for done in job.done { done(ok) }
            pump(owner)
        }
    }

    @discardableResult
    private func run(_ job: DraftJob) async -> Bool {
        let reply = await hub.call(job.channel, [.object(job.args)])
        let value = try? reply.get()
        let ok = value?["ok"]?.bool == true
        if job.channel == DraftJob.write {
            switch value?["error"]?.string {
            case "secret": job.refused?(.secret)
            case "too-large": job.refused?(.tooLarge)
            default: job.refused?(nil)
            }
            if !ok, let then = job.then, then.owner != job.owner { gone.remove(then.owner) }
        }
        if ok, let then = job.then { await run(then) }
        return ok
    }
}
