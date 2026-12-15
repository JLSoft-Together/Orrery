import XCTest
import SwiftUI
import AppKit
import OrreryBridge
import OrreryUI
import FeatureRail
@testable import FeatureOrbit

@MainActor
final class OrbitTests: XCTestCase {
    static let local = MachineInfo(id: MachineInfo.localId, name: "mac", link: .local, reach: .online)

    func inputs(_ snap: MonitorSnapshot, spans: [ToolSpan] = []) -> [OrbitMachineInput] {
        var state = MonitorState(snapshot: snap)
        if !spans.isEmpty { state.apply(.toolSpans(ToolSpansData(spans: spans))) }
        return [OrbitMachineInput(info: Self.local, state: state)]
    }

    func model() -> OrbitModel {
        OrbitModel(defaults: UserDefaults(suiteName: "orbit-\(UUID().uuidString)")!)
    }

    func testBucketsCountsAndOrder() {
        let snap = SampleData.fixtureSnapshot()
        let m = model()
        m.update(inputs(snap), pins: [SessionPins.key(SessionRef(id: "t3"))])
        XCTAssertEqual(m.counts.total, snap.terminals.count)
        XCTAssertEqual(m.counts.needs, 1)
        XCTAssertEqual(m.counts.running, 2)
        XCTAssertEqual(m.counts.ended, 1)
        XCTAssertEqual(m.sections.map(\.bucket), [.needs, .running, .idle, .ended])
        XCTAssertEqual(m.sections.first { $0.bucket == .idle }?.cards.first?.id, SessionPins.key(SessionRef(id: "t3")))
        XCTAssertTrue(m.sections.first { $0.bucket == .idle }?.cards.first?.pinned ?? false)
    }

    func testFiltersAndSearchFoldDiacritics() {
        var snap = SampleData.fixtureSnapshot()
        snap.terminals[0].alias = "Sửa rail"
        let m = model()
        m.update(inputs(snap), pins: [])
        m.filter.query = "sua"
        XCTAssertEqual(m.shownCount, 1)
        m.filter = OrbitFilter(provider: .codex)
        XCTAssertEqual(m.sections.flatMap(\.cards).map(\.ref.id), ["t2"])
        m.filter = OrbitFilter(bucket: .running)
        XCTAssertTrue(m.sections.allSatisfy { $0.bucket == .running })
        m.filter = OrbitFilter(query: "zzzz")
        XCTAssertTrue(m.sections.isEmpty)
    }

    func testProjectGroupingPutsNeedsFirst() {
        let m = model()
        m.grouping = .project
        m.update(inputs(SampleData.scaled(sessions: 12, agents: 2)), pins: [])
        let first = m.sections.first
        XCTAssertNotNil(first)
        XCTAssertGreaterThan(first?.needs ?? 0, 0)
        XCTAssertNil(first?.bucket)
    }

    func testFreezeKeepsOrderWhileHolding() {
        var snap = SampleData.scaled(sessions: 8, agents: 1)
        let m = model()
        m.grouping = .project
        m.update(inputs(snap), pins: [])
        let before = m.sections.flatMap(\.cards).map(\.id)
        m.holding = true
        for i in snap.terminals.indices { snap.terminals[i].lastActivityAt = SampleData.iso(Double(snap.terminals.count - i)) }
        m.update(inputs(snap), pins: [])
        XCTAssertEqual(m.sections.flatMap(\.cards).map(\.id), before)
        m.holding = false
        XCTAssertNotEqual(m.sections.flatMap(\.cards).map(\.id), before)
    }

    func testCardStatusLineUsesWaitReasonAndOpenFileSpan() {
        let snap = SampleData.fixtureSnapshot()
        let now = Date()
        let spans = [ToolSpan(id: "x", terminalId: "t1", agentId: "t1:main", tool: "Edit", start: SampleData.iso(3, now: now), path: "/r/src/rail/fold.rs", access: .edit)]
        let cards = OrbitCardBuilder.cards(inputs(snap, spans: spans), pins: [], now: now)
        let t1 = cards.first { $0.ref.id == "t1" }
        XCTAssertEqual(t1?.file?.name, "fold.rs")
        XCTAssertEqual(t1?.file?.access, .edit)
        XCTAssertEqual(t1?.subagents.count, 2)
        let t2 = cards.first { $0.ref.id == "t2" }
        XCTAssertTrue(t2?.detail?.hasPrefix("permission prompt") ?? false)
        XCTAssertTrue(t2?.needsOwner ?? false)
    }

    func testDetailLanesFilesAndEvents() {
        let snap = SampleData.fixtureSnapshot()
        let state = inputs(snap, spans: SampleData.spans(for: snap))[0].state
        let d = SessionDetailBuilder.build(snap.terminals[0], state: state, machine: Self.local)
        XCTAssertEqual(d.lanes.first?.main, true)
        XCTAssertEqual(d.lanes.count, 3)
        XCTAssertTrue(d.lanes.dropFirst().allSatisfy { $0.depth == 1 })
        XCTAssertTrue(d.lanes.allSatisfy { (0...1.0001).contains($0.spec.start) && $0.spec.end >= $0.spec.start })
        XCTAssertFalse(d.files.isEmpty)
        XCTAssertEqual(d.files.first?.access, .edit)
        XCTAssertFalse(d.events.isEmpty)
        XCTAssertEqual(d.events, d.events.sorted { ($0.at, $0.id) > ($1.at, $1.id) })
        XCTAssertTrue(d.canStop)
        let stale = MachineInfo(id: MachineInfo.localId, name: "mac", link: .local, reach: .stale)
        XCTAssertFalse(SessionDetailBuilder.build(snap.terminals[0], state: state, machine: stale).canStop)
        let ended = snap.terminals.first { $0.id == "t9" }!
        let de = SessionDetailBuilder.build(ended, state: state, machine: Self.local)
        XCTAssertTrue(de.ended)
        XCTAssertFalse(de.canStop)
    }

    func testSelectionClearsWhenSessionGoes() {
        var snap = SampleData.fixtureSnapshot()
        let m = model()
        m.update(inputs(snap), pins: [])
        m.select(SessionRef(id: "t2"))
        XCTAssertEqual(m.detail?.ref.id, "t2")
        snap.terminals.removeAll { $0.id == "t2" }
        m.update(inputs(snap), pins: [])
        XCTAssertNil(m.detail)
        XCTAssertNil(m.selected)
    }

    func testRenameFlowReturnsAliasOnce() {
        let m = model()
        m.update(inputs(SampleData.fixtureSnapshot()), pins: [])
        m.beginRename(SessionRef(id: "t1"))
        XCTAssertEqual(m.rename.draft, "Fix rail fold state")
        m.rename.draft = "Rail fold"
        let r = m.endRename()
        XCTAssertEqual(r?.0, SessionRef(id: "t1"))
        XCTAssertEqual(r?.1, "Rail fold")
        XCTAssertNil(m.endRename())
        m.beginRename(SessionRef(id: "t1"))
        m.cancelRename()
        XCTAssertNil(m.renaming)
    }

    func testRailPinsSortFirstAndStarProject() {
        let snap = SampleData.fixtureSnapshot()
        let input = RailMachineInput(info: Self.local, state: MonitorState(snapshot: snap))
        let pinned = SessionPins.key(SessionRef(id: "t9"))
        let tree = RailTree.build([input], noBranch: "-", pins: [pinned], favorites: ["/Users/dev/work/orrery"])
        let rows = RailFlatten.rows(tree, collapsed: [])
        let project = rows.first { if case .project = $0.kind { $0.title == "orrery" } else { false } }
        XCTAssertTrue(project?.marked ?? false)
        let wt = tree.machines[0].projects.flatMap(\.worktrees).first { $0.sessions.contains { $0.id == "t9" } }
        XCTAssertEqual(wt?.sessions.first?.id, "t9")
        XCTAssertTrue(rows.first { $0.session?.id == "t9" && $0.isSession }?.marked ?? false)
    }

    func testThirtyBySixStaysWithinFrameBudget() {
        let now = Date()
        let snap = SampleData.scaled(sessions: 30, agents: 6, now: now)
        let ins = inputs(snap, spans: SampleData.spans(for: snap, perAgent: 20, now: now))
        let m = model()
        let rail = RailModel(defaults: UserDefaults(suiteName: "rail-\(UUID().uuidString)")!, gitFiles: nil)
        let railIn = ins.map { RailMachineInput(info: $0.info, state: $0.state) }
        m.select(SessionRef(id: "x0"))
        let rounds = 40
        let start = CFAbsoluteTimeGetCurrent()
        for i in 0..<rounds {
            let t = now.addingTimeInterval(Double(i))
            m.update(ins, pins: [], now: t)
            rail.update(railIn, noBranch: "-", now: t)
        }
        let perUpdate = (CFAbsoluteTimeGetCurrent() - start) / Double(rounds) * 1000
        print("orbit+rail derive 30x6 per update ms:", String(format: "%.2f", perUpdate))
        XCTAssertEqual(m.counts.total, 30)
        XCTAssertEqual(m.detail?.lanes.count, 6)
        XCTAssertLessThan(perUpdate, 8)
    }

    func testThirtyBySixRenderAndUpdateTiming() {
        let now = Date()
        let snap = SampleData.scaled(sessions: 30, agents: 6, now: now)
        let ins = inputs(snap, spans: SampleData.spans(for: snap, perAgent: 20, now: now))
        let m = model()
        m.update(ins, pins: [])
        m.select(SessionRef(id: "x0"))
        let theme = ThemeStore(defaults: UserDefaults(suiteName: "t-\(UUID().uuidString)")!, override: ThemeId.galaxy.rawValue)
        let actions = OrbitActions(open: { _ in }, viewChanges: { _ in }, menu: { _ in [] }, rename: { _, _ in }, togglePin: { _ in }, stop: { _ in }, dismiss: { _ in })
        let view = NSHostingView(rootView: OrbitView(model: m, actions: actions, loading: false).environment(theme))
        view.frame = CGRect(x: 0, y: 0, width: 1400, height: 900)
        let window = NSWindow(contentRect: view.frame, styleMask: [.borderless], backing: .buffered, defer: false)
        window.contentView = view
        let first = CFAbsoluteTimeGetCurrent()
        view.layoutSubtreeIfNeeded()
        view.display()
        let firstMs = (CFAbsoluteTimeGetCurrent() - first) * 1000
        var frames: [Double] = []
        for i in 1...30 {
            let t0 = CFAbsoluteTimeGetCurrent()
            m.update(ins, pins: [], now: now.addingTimeInterval(Double(i)))
            view.layoutSubtreeIfNeeded()
            view.display()
            frames.append((CFAbsoluteTimeGetCurrent() - t0) * 1000)
        }
        frames.sort()
        let p50 = frames[frames.count / 2]
        let p95 = frames[Int(Double(frames.count) * 0.95) - 1]
        print("orbit 30x6 first ms:", String(format: "%.1f", firstMs), "update p50:", String(format: "%.1f", p50), "p95:", String(format: "%.1f", p95))
        XCTAssertLessThan(p50, 16.7)
        XCTAssertLessThan(p95, 33)
    }
}
