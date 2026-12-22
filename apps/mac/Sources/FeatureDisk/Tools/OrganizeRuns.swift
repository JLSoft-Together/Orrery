import Foundation
import OrreryBridge
import OrreryUI

extension OrganizeModel {
    public func preview() async {
        guard !busy, let source = state.value?.source, !source.isEmpty else { return }
        dropPlan()
        section = .plan
        notice = nil
        issues = []
        plan = .loading
        let mine = planGeneration
        let reply = await hub.call("ccm:organize-plan", [.object(["source": .string(source)])])
        guard mine == planGeneration else { return }
        plan = Load.from(reply, OrgSpec.parsePlan)
    }

    public func toggleItem(_ id: String) {
        guard !busy, plan.value?.items.contains(where: { $0.id == id }) == true else { return }
        if excluded.remove(id) == nil { excluded.insert(id) }
    }

    public func askRun() {
        guard !busy, pending == nil, let p = plan.value, p.error == nil, !p.kept(excluded).isEmpty else { return }
        pending = .run(plan: p.id, excluded: excluded)
    }

    public func askUndo(_ run: String) {
        guard !busy, pending == nil, state.value?.runs.contains(where: { $0.id == run && !$0.undone }) == true else { return }
        pending = .undo(run: run)
    }

    public func toggleAuto() async {
        guard !busy, pending == nil, let s = state.value else { return }
        if s.auto {
            await patch(["auto": .bool(false)])
        } else {
            pending = OrgTicket.auto(s)
        }
    }

    public func cancelPending() {
        pending = nil
    }

    public func confirmPending() async {
        guard let ticket = pending else { return }
        pending = nil
        guard !busy, ticket.holds(state: state.value, plan: plan.value, excluded: excluded) else {
            notice = .warning(L.s("m7.org.stale"))
            return
        }
        switch ticket {
        case .run(let id, let skip):
            guard let v = await send("ccm:organize-run", .object(["plan": .string(id), "exclude": ToolParse.strings(skip.sorted())])) else {
                dropPlan()
                await load()
                return
            }
            await ran(v)
        case .undo(let run):
            guard let v = await send("ccm:organize-undo", .object(["run": .string(run)])) else {
                await load()
                return
            }
            await undid(v)
        case .auto:
            await patch(["auto": .bool(true)])
        }
    }

    private func ran(_ v: JSONValue) async {
        dropPlan()
        if let code = v["error"]?.string {
            notice = .error(OrgSpec.errorText(code))
            return
        }
        let failed = OrgSpec.parseIssues(v["failed"])
        let text = L.f("m7.org.ran", "\(Int(ToolParse.num(v["moved"])))", DiskFormat.size(ToolParse.num(v["bytes"])), "\(failed.count)")
        section = .runs
        await load()
        issues = failed
        notice = failed.isEmpty ? .info(text) : .warning(text)
    }

    private func undid(_ v: JSONValue) async {
        if let code = v["error"]?.string {
            notice = .error(OrgSpec.errorText(code))
            await load()
            return
        }
        let conflicts = OrgSpec.parseIssues(v["conflicts"])
        let text = L.f("m7.org.undid", "\(Int(ToolParse.num(v["restored"])))", "\(conflicts.count)")
        await load()
        issues = conflicts
        notice = conflicts.isEmpty ? .info(text) : .warning(text)
    }

    public func scanJunk() async {
        guard !busy, !junk.isLoading else { return }
        junkGeneration += 1
        let mine = junkGeneration
        junk = .loading
        picks.clear()
        outcome.clear()
        notice = nil
        let reply = await hub.call("ccm:organize-junk", [])
        guard mine == junkGeneration else { return }
        junk = Load.from(reply, OrgSpec.parseJunk)
    }

    public func toggleJunk(_ path: String) {
        guard !busy, junk.value?.items.contains(where: { $0.path == path }) == true else { return }
        picks.toggle(path, size: 0)
    }

    public func removeJunk() async {
        guard !busy, !picks.isEmpty else { return }
        guard picks.verify((junk.value?.items ?? []).map { ToolItem(id: $0.path, size: 0) }) else {
            notice = .listChanged
            return
        }
        busy = true
        notice = nil
        outcome.clear()
        let mine = junkGeneration
        let (done, note) = outcome.apply(await hub.call("ccm:diskmap-delete", DiskDTO.deleteArgs(paths: picks.ids, permanent: false)))
        busy = false
        notice = note
        picks.remove(done)
        if mine == junkGeneration, var now = junk.value {
            now.items.removeAll { done.contains($0.path) }
            junk = .ready(now)
        }
    }

    func handle(_ ev: ChannelEvent) {
        guard ev.name == "ccm:organize-changed", state.value != nil else { return }
        Task { await load() }
    }
}
