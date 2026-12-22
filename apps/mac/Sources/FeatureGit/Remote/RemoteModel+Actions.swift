import Foundation
import OrreryBridge
import OrreryUI

extension RemoteModel {
    public func openCreate() async {
        guard canCreate, let head = branch else { return }
        let mine = seq
        form = PrForm(head: head, title: PrForm.title(from: head))
        let reply = await request("ccm:gh-pr", ["op": .string("base")])
        guard mine == seq, form != nil else { return }
        switch reply {
        case .success(let v):
            let bases = PrBases(defaultBranch: v["default"]?.string ?? "", branches: v["branches"]?.array?.compactMap(\.string) ?? [])
            let chosen = form?.base ?? bases.choices(head: head).first
            form?.base = chosen
            form?.bases = .ready(bases)
        case .failure(let e):
            form?.bases = .failed(e)
        }
    }

    public func cancelCreate() {
        if form?.creating != true { form = nil }
    }

    public func create() async {
        guard var next = form, next.ready, next.head == branch, let base = next.base else { return }
        let mine = seq
        next.creating = true
        next.error = nil
        form = next
        let reply = await request("ccm:gh-pr", [
            "op": .string("create"), "base": .string(base), "head": .string(next.head),
            "title": .string(String(next.title.trimmingCharacters(in: .whitespacesAndNewlines).prefix(PrForm.titleMax))),
            "body": .string(String(next.body.prefix(PrForm.bodyMax))),
        ])
        guard mine == seq else { return }
        switch reply {
        case .success(let v):
            guard let made = PullRequest.parse(v["pr"]) else {
                form?.creating = false
                form?.error = CoreOpError("failed")
                return
            }
            form = nil
            note = nil
            pr = .ready(made)
            closed = nil
            if made.headSha.isEmpty { ci = .idle } else { await loadCi(sha: made.headSha) }
        case .failure(let e):
            form?.creating = false
            form?.error = e.cancelled ? nil : e
        }
    }

    public func merge() async {
        guard canMerge, let target = current else { return }
        let mine = seq
        merging = true
        note = nil
        let reply = await request("ccm:gh-pr", [
            "op": .string("merge"), "number": .number(Double(target.number)), "method": .string(method.rawValue), "sha": .string(target.headSha),
            "base": .string(target.base), "head": .string(target.head), "deleteBranch": .bool(deleteBranch),
        ])
        guard mine == seq else { return }
        merging = false
        switch reply {
        case .success(let v):
            guard v["merged"]?.bool == true else {
                note = GitNote(text: L.s("m3.err.notMergeable"), error: true)
                return
            }
            var text = L.f("m3.pr.merged", String((v["sha"]?.string ?? "").prefix(8)))
            if v["deleteError"]?["error"]?.string != nil { text += " " + L.s("m3.pr.branchKept") }
            note = GitNote(text: text, error: false)
            pr = .ready(nil)
            ci = .idle
            await load(ask: false)
        case .failure(let e):
            if !e.cancelled { note = GitNote(text: RemoteText.error(e, mask: mask), error: true) }
        }
    }

    public func removeBranch() async {
        guard !merging, let target = closedPr else { return }
        let mine = seq
        merging = true
        note = nil
        let reply = await request("ccm:gh-pr", ["op": .string("deleteBranch"), "branch": .string(target.head)])
        guard mine == seq else { return }
        merging = false
        switch reply {
        case .success(let v):
            if v["branchDeleted"]?.bool == true {
                closed = nil
                note = GitNote(text: L.f("m3.pr.branchDeleted", target.head), error: false)
            } else {
                note = GitNote(text: L.s("m3.err.failed"), error: true)
            }
        case .failure(let e):
            if !e.cancelled { note = GitNote(text: RemoteText.error(e, mask: mask), error: true) }
        }
    }

    public func openLog(_ run: CiRun) async {
        guard let job = run.jobId else { return }
        let mine = seq
        logName = run.name
        logJob = job
        log = .loading
        let reply = await request("ccm:gh-ci", ["op": .string("log"), "jobId": .number(Double(job)), "lines": .number(Double(CiLog.shown))])
        guard mine == seq, logJob == job else { return }
        switch reply {
        case .success(let v):
            let lines = v["lines"]?.array?.compactMap(\.string) ?? []
            log = .ready(CiLog(lines: lines.suffix(CiLog.shown).map(mask), cut: v["cut"]?.bool == true || lines.count > CiLog.shown))
        case .failure(let e):
            log = .failed(e)
        }
    }

    public func closeLog() {
        logJob = nil
        log = .idle
    }

    public func loadIssues() async {
        guard !root.isEmpty else { return }
        issueSeq += 1
        let mine = issueSeq
        issues = .loading
        issue = .idle
        let reply = await request("ccm:gh-issues", ["op": .string("list")])
        guard mine == issueSeq else { return }
        switch reply {
        case .success(let v): issues = .ready(v["issues"]?.array?.compactMap(IssueRow.parse) ?? [])
        case .failure(let e): issues = .failed(e)
        }
    }

    public func openIssue(_ number: Int) async {
        issueSeq += 1
        let mine = issueSeq
        issue = .loading
        let reply = await request("ccm:gh-issues", ["op": .string("view"), "number": .number(Double(number))])
        guard mine == issueSeq else { return }
        switch reply {
        case .success(let v): issue = IssueDetail.parse(v["issue"]).map { .ready($0) } ?? .failed(CoreOpError("failed"))
        case .failure(let e): issue = .failed(e)
        }
    }

    public func closeIssue() {
        issueSeq += 1
        issue = .idle
    }

    public func web(_ raw: String?) {
        if let url = RemoteText.web(raw) { openWeb(url) }
    }
}
