import XCTest
@preconcurrency import OrreryFFI
@testable import OrreryBridge

final class CoreDerivedTests: XCTestCase {
    static func frame(
        rev: UInt64 = 1, full: Bool = false, stale: Bool = false, terminals: [String] = [], removed: [String] = [], order: [String]? = nil,
        header: HeaderDto? = nil, rail: RailFrameDto? = nil, tree: RailTreeDto? = nil, statusBar: [StatusCellDto]? = nil, inbox: [InboxItemDto]? = nil, entities: EntitiesDto? = nil
    ) -> FrameDto {
        FrameDto(
            rev: rev, baseRev: rev - 1, full: full, stale: stale, urgent: false, slices: 0, terminals: terminals, terminalsRemoved: removed,
            terminalOrder: order, agents: [], agentsRemoved: [], links: [], linksRemoved: [], activityAppended: 0, header: header,
            rail: rail, tree: tree, statusBar: statusBar, inbox: inbox, usage: nil, entities: entities, notify: nil
        )
    }

    static func item(_ key: String, state: String = "running") -> RailItemDto {
        let row = RailRowDto(
            key: key, paneKey: "p-\(key)", tabKey: "g1", kind: "agent", preset: "claude", agent: "claude", task: "t-\(key)", ordinal: "", state: state,
            subagents: 0, run: nil, since: 0, focused: false, tabActive: true, group: nil, twin: nil, peer: nil, project: nil, sub: nil
        )
        return RailItemDto(key: key, kind: "row", row: row, group: nil, project: nil)
    }

    static func head(_ key: String, needs: UInt32 = 0) -> RailHeadDto {
        RailHeadDto(key: key, name: key, root: nil, live: true, active: false, needs: needs, failed: 0, tabKeys: ["g1"], history: [], checkouts: [])
    }

    static func inboxItem(_ id: String, terminal: String?, question: String? = nil) -> InboxItemDto {
        InboxItemDto(id: id, reason: "ask", group: "g", terminalId: terminal, paneKey: "pane-1", since: nil, stamp: "s1", note: nil, question: question, file: nil, peer: nil)
    }

    static func treeNode(_ id: String, kind: String = "session", depth: UInt32 = 2) -> TreeNodeDto {
        TreeNodeDto(
            id: id, kind: kind, depth: depth, label: id, expandable: false, folded: false, live: true, active: false, sessions: 0, needs: 1, failed: 0,
            state: "asked", dot: nil, tone: nil, agent: "claude", model: nil, age: "2m", branch: nil, path: nil, paneKey: "p-\(id)", tabKey: nil, focused: true
        )
    }

    func testTreeAndStatusBarReplaceWhenPresentAndSurviveOtherFrames() {
        var d = CoreDerived()
        XCTAssertNil(d.tree)
        XCTAssertTrue(d.statusBar.isEmpty)
        let tree = RailTreeDto(pages: [AppPageDto(id: "usage", badge: 2)], nodes: [Self.treeNode("m:local", kind: "machine", depth: 0), Self.treeNode("s:1")], sessions: 1, needs: 1)
        let cell = StatusCellDto(id: "claude", stale: false, tone: "warn", text: "72%", count: nil, name: "claude", windows: [QuotaWindowDto(key: "5h", used: 72, tone: "warn", resetsAt: 10, fullAt: nil)], ready: nil)
        d.apply(Self.frame(rev: 1, tree: tree, statusBar: [cell]))
        XCTAssertEqual(d.tree?.nodes.map(\.id), ["m:local", "s:1"])
        XCTAssertEqual(d.tree?.nodes[1].paneKey, "p-s:1")
        XCTAssertEqual(d.tree?.pages.first?.badge, 2)
        XCTAssertEqual(d.statusBar.first?.windows.first?.used, 72)
        XCTAssertEqual(d.statusBar.first?.tone, "warn")
        d.apply(Self.frame(rev: 2))
        XCTAssertEqual(d.tree?.sessions, 1)
        XCTAssertEqual(d.statusBar.count, 1)
        d.apply(Self.frame(rev: 3, tree: RailTreeDto(pages: [], nodes: [], sessions: 0, needs: 0), statusBar: []))
        XCTAssertTrue(d.tree?.nodes.isEmpty == true)
        XCTAssertTrue(d.statusBar.isEmpty)
    }

    func testHeaderAndStaleReplaceOnEachFrame() {
        var d = CoreDerived()
        d.apply(Self.frame(rev: 1, header: HeaderDto(needs: 2, running: 3, idle: 1, ended: 0, worst: WorstLimitDto(provider: "claude", key: "5h", left: 12, level: "warn"), worstStale: false, risk: nil)))
        XCTAssertEqual(d.header?.needs, 2)
        XCTAssertEqual(d.header?.worstLeft, 12)
        d.apply(Self.frame(rev: 2, stale: true))
        XCTAssertTrue(d.stale)
        XCTAssertEqual(d.header?.running, 3)
    }

    func testRailDeltaUpsertsRemovesAndReorders() {
        var d = CoreDerived()
        let first = RailFrameDto(heads: [Self.head("h1", needs: 1)], delta: RailDeltaDto(upserted: [Self.item("a"), Self.item("b")], removed: [], order: ["a", "b"]))
        d.apply(Self.frame(rev: 1, full: true, rail: first))
        XCTAssertEqual(d.railRows.map(\.key), ["a", "b"])
        XCTAssertEqual(d.railHeads.map(\.needs), [1])
        let second = RailFrameDto(heads: nil, delta: RailDeltaDto(upserted: [Self.item("b", state: "waiting"), Self.item("c")], removed: ["a"], order: nil))
        d.apply(Self.frame(rev: 2, rail: second))
        XCTAssertEqual(d.railRows.map(\.key), ["b", "c"])
        XCTAssertEqual(d.railItems["b"]?.state, "waiting")
        XCTAssertEqual(d.railHeads.count, 1)
        let third = RailFrameDto(heads: [], delta: RailDeltaDto(upserted: [], removed: [], order: ["c", "b"]))
        d.apply(Self.frame(rev: 3, rail: third))
        XCTAssertEqual(d.railRows.map(\.key), ["c", "b"])
        XCTAssertTrue(d.railHeads.isEmpty)
    }

    func testFullFrameResetsRailAndTerminals() {
        var d = CoreDerived()
        d.apply(Self.frame(rev: 1, terminals: ["t1"], rail: RailFrameDto(heads: nil, delta: RailDeltaDto(upserted: [Self.item("a")], removed: [], order: ["a"]))))
        d.apply(Self.frame(rev: 2, full: true, terminals: ["t2"], rail: RailFrameDto(heads: nil, delta: RailDeltaDto(upserted: [Self.item("z")], removed: [], order: ["z"]))))
        XCTAssertEqual(d.railRows.map(\.key), ["z"])
        XCTAssertEqual(d.terminalOrder, ["t2"])
    }

    func testTerminalIdsTrackUpsertRemoveAndOrder() {
        var d = CoreDerived()
        XCTAssertEqual(d.apply(Self.frame(rev: 1, terminals: ["a", "b"])), ["a", "b"])
        d.apply(Self.frame(rev: 2, terminals: ["c"], removed: ["a"]))
        XCTAssertEqual(d.terminalOrder, ["b", "c"])
        d.apply(Self.frame(rev: 3, order: ["c", "b"]))
        XCTAssertEqual(d.terminalOrder, ["c", "b"])
    }

    func testTerminalJsonIsStoredOnlyForLiveIds() {
        var d = CoreDerived()
        d.apply(Self.frame(rev: 1, terminals: ["a"]))
        d.store(terminals: [#"{"id":"a","title":"A","status":"working"}"#, #"{"id":"zz","title":"Z","status":"idle"}"#, "not json"])
        XCTAssertEqual(d.orderedTerminals.map(\.id), ["a"])
        d.apply(Self.frame(rev: 2, removed: ["a"]))
        XCTAssertTrue(d.terminals.isEmpty)
    }

    func testInboxReplacedWhenPresentKeptWhenAbsent() {
        var d = CoreDerived()
        d.apply(Self.frame(rev: 1, inbox: [Self.inboxItem("i1", terminal: "t1", question: "Run tests?")]))
        XCTAssertEqual(d.inboxItem(forTerminal: "t1")?.question, "Run tests?")
        XCTAssertEqual(d.inboxItem(forTerminal: "t1")?.paneKey, "pane-1")
        d.apply(Self.frame(rev: 2))
        XCTAssertEqual(d.inbox.count, 1)
        d.apply(Self.frame(rev: 3, inbox: []))
        XCTAssertTrue(d.inbox.isEmpty)
    }

    func testMarksMapAndReduce() {
        let dto = MarksDto(
            finished: [FinishedCommandDto(id: 1, trusted: true, command: "ls", exitCode: 0, elapsedMs: 12, endedAt: 100, line: 4, hash: 5)], dropped: [],
            running: 2, runningChanged: true, bookmarks: [BookmarkDto(id: 9, kind: "error", line: 4, detail: "ls", hash: 5)], bookmarksDropped: [],
            history: [CmdEntryDto(cmd: "ls", code: 0, ms: 12, at: 100)]
        )
        var m = ShellMarks()
        m.apply(HubMarks(dto))
        XCTAssertEqual(m.last?.command, "ls")
        XCTAssertEqual(m.running, 2)
        XCTAssertEqual(m.bookmark(atLine: 4)?.id, 9)
        var next = HubMarks()
        next.dropped = [1]
        next.bookmarksDropped = [9]
        next.runningChanged = true
        m.apply(next)
        XCTAssertNil(m.last)
        XCTAssertNil(m.running)
        XCTAssertTrue(m.bookmarks.isEmpty)
        XCTAssertEqual(m.history.count, 1)
    }

    func testHistoryIsCapped() {
        var m = ShellMarks()
        var batch = HubMarks()
        batch.history = (0..<(ShellMarks.historyCap + 30)).map { HubHistoryEntry(command: "c\($0)", code: 0, ms: 1, at: UInt64($0)) }
        m.apply(batch)
        XCTAssertEqual(m.history.count, ShellMarks.historyCap)
        XCTAssertEqual(m.history.last?.command, "c\(ShellMarks.historyCap + 29)")
    }

    func testTermEventMapsResizedAndMarks() {
        XCTAssertEqual(HubEvent(.resized(cols: 120, rows: 40)), .resized(cols: 120, rows: 40))
        let empty = MarksDto(finished: [], dropped: [], running: nil, runningChanged: false, bookmarks: [], bookmarksDropped: [], history: [])
        XCTAssertEqual(HubEvent(.marks(marks: empty)), .marks(HubMarks()))
        XCTAssertEqual(HubEvent(.ready(id: "p", pid: 5, cwd: "/w", replay: false, cols: 80, rows: 24)), .ready(id: "p", pid: 5, cwd: "/w", replay: false))
    }

    func testMenuAnswerPicksOnlyPlainNumberedItems() {
        let items = [HubMenuItem(index: 1, label: "Yes"), HubMenuItem(index: 2, label: "Other", isOther: true), HubMenuItem(index: 3, label: "Send", isSubmit: true)]
        let menu = HubMenu(owner: "p", kind: "ask", agent: "claude", question: "q", numbered: true, items: items)
        XCTAssertEqual(MenuAnswer.item(forKey: "1", in: menu), 1)
        XCTAssertNil(MenuAnswer.item(forKey: "2", in: menu))
        XCTAssertNil(MenuAnswer.item(forKey: "3", in: menu))
        XCTAssertNil(MenuAnswer.item(forKey: "9", in: menu))
        XCTAssertNil(MenuAnswer.item(forKey: "y", in: menu))
        let plain = HubMenu(owner: "p", kind: "ask", agent: "claude", question: "q", numbered: false, items: items)
        XCTAssertNil(MenuAnswer.item(forKey: "1", in: plain))
    }

    func testMenuDtoMapsItems() {
        let dto = MenuChoicesDto(
            owner: "p", kind: "permission", agent: "codex", question: "Allow?", numbered: true, sinceMs: 5,
            items: [MenuItemDto(index: 1, label: "Yes", row: 3, selected: true, isOther: false, isSubmit: false)]
        )
        let menu = HubMenu(dto)
        XCTAssertEqual(menu.items, [HubMenuItem(index: 1, label: "Yes", selected: true)])
        XCTAssertEqual(menu.agent, "codex")
    }
}
