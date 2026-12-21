package dev.ccm.orrery.remote.feature.home.domain

import dev.ccm.orrery.remote.feature.home.api.SwitchRow
import dev.ccm.orrery.remote.remote.link.CalmTracker
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import java.time.ZoneOffset
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class HomeDomainTest {
    private val ready = LinkState(LinkStatus.Ready, LinkRoute.Lan)

    @Test
    fun sameNameDifferentKeyStaysTwoMachines() {
        val g = groupMachines(listOf(mk("a", "PC", 1), mk("b", "PC", 2)), emptySet())
        assertEquals(listOf("a", "b"), g.primary.map { it.id })
        assertTrue(g.duplicates.isEmpty())
    }

    @Test
    fun sameKeyMergesReadyThenAliveThenNewest() {
        val a = mk("a", "PC", 1, at = 100, revoked = true)
        val b = mk("b", "Other", 1, at = 50)
        val c = mk("c", "PC", 1, at = 200)
        assertEquals(listOf("c"), groupMachines(listOf(a, b, c), emptySet()).primary.map { it.id })
        assertEquals(listOf("b"), groupMachines(listOf(a, b, c), setOf("b")).primary.map { it.id })
        assertEquals(listOf("a", "b"), groupMachines(listOf(a, b, c), emptySet()).duplicates.map { it.id })
    }

    @Test
    fun sameIdMergesEvenWithDifferentKeys() {
        val g = groupMachines(listOf(mk("a", "PC", 1), mk("a", "PC", 2, at = 5)), emptySet())
        assertEquals(1, g.primary.size)
        assertEquals(1, g.duplicates.size)
    }

    @Test
    fun zeroKeysNeverMergeByKey() {
        assertEquals(2, groupMachines(listOf(mk("a", "PC", 0), mk("b", "Mac", 0)), emptySet()).primary.size)
    }

    @Test
    fun groupingKeepsOnePerKeyAndPrefersReadyThenNewest() {
        val shared = { m: dev.ccm.orrery.remote.remote.machines.Machine -> m.copy(mkey = key(7)) }
        val a = shared(mk("a", "PC", 1, at = 100, revoked = true))
        val b = shared(mk("b", "PC", 1, at = 50))
        val c = shared(mk("c", "PC", 1, at = 200))
        val d = mk("d", "Mac", 10, at = 10)
        assertEquals(listOf("c", "d"), groupMachines(listOf(a, b, c, d), emptySet()).primary.map { it.id })
        assertEquals(listOf("a", "b"), groupMachines(listOf(a, b, c, d), emptySet()).duplicates.map { it.id })
        assertEquals(listOf("b", "d"), groupMachines(listOf(a, b, c, d), setOf("b")).primary.map { it.id })
    }

    @Test
    fun switchableDropsRevokedAndDuplicates() {
        val list = listOf(mk("a", "A", 1), mk("r", "R", 2, revoked = true), mk("c", "A", 1, at = 5))
        assertEquals(listOf("a"), switchableMachines(list, emptySet()).map { it.id })
    }

    @Test
    fun uniqueNamesStayPlain() {
        assertEquals(mapOf("a" to "PC", "b" to "Mac"), machineLabels(listOf(mk("a", "PC", 1), mk("b", "Mac", 2))))
    }

    @Test
    fun sameNameUsesOsWhenItTellsThemApart() {
        val out = machineLabels(listOf(mk("a", "PC", 1), mk("b", "PC", 2))) { if (it == "a") "Windows" else "macOS" }
        assertEquals(mapOf("a" to "PC (Windows)", "b" to "PC (macOS)"), out)
    }

    @Test
    fun sameNameFallsBackToPairedDate() {
        val out = machineLabels(listOf(mk("a", "PC", 1, at = 1797249600), mk("b", "PC", 2, at = 1789992000)), ZoneOffset.UTC)
        assertEquals("PC (14/12/2026)", out["a"])
        assertEquals("PC (21/09/2026)", out["b"])
    }

    @Test
    fun sameOsOnBothFallsBackToDateAndAliasCountsAsName() {
        val out = machineLabels(listOf(mk("a", "X", 1, alias = "Home"), mk("b", "Y", 2, alias = "Home"))) { "Linux" }
        assertTrue(out.getValue("a").startsWith("Home ("))
        assertFalse(out.getValue("a") == "Home (Linux)")
    }

    @Test
    fun osOfHelloReadsOsThenPlatform() {
        assertEquals("Windows 11", osOfHello(json("{\"os\":\" Windows 11 \"}")))
        assertEquals("darwin", osOfHello(json("{\"platform\":\"darwin\"}")))
        assertNull(osOfHello(json("{\"os\":3}")))
        assertNull(osOfHello(null))
    }

    @Test
    fun clockAndDayText() {
        assertEquals("12:00", clockText(1797249600_000L, ZoneOffset.UTC))
        assertEquals("14/12", pairedDayText(1797249600, ZoneOffset.UTC))
    }

    @Test
    fun tallyCountsWorkingIdleNeeds() {
        val ws = workspace(pane("p1", "asked"), pane("p2", "failed"), pane("p3", "working"), pane("p4", "subagents"), pane("p5"), pane("p6", "done"))
        val t = tallyOf(ws)
        assertEquals(PaneTally(panes = 6, working = 2, idle = 1, needs = 2), t)
        assertEquals(5, t.chipTotal)
    }

    @Test
    fun tallyDedupesPaneKeysAndSkipsBadNodes() {
        val ws = json("{\"tabs\":[{\"key\":\"t\",\"panes\":[{\"key\":\"a\",\"rail\":\"asked\"},{\"key\":\"a\",\"rail\":\"working\"},{\"nokey\":1},5]},{\"panes\":[{\"key\":\"x\"}]},7]}")
        assertEquals(PaneTally(panes = 1, working = 1), tallyOf(ws))
        assertEquals(PaneTally.None, tallyOf(null))
    }

    @Test
    fun inboxWaitingFromAttentionWhenNotInboxMode() {
        val ws = workspace(pane("a", "asked"), pane("b", "failed"), pane("c", attention = "waiting"), pane("d", "done", attention = "done"), pane("e", "working"))
        assertEquals(3, inboxWaitingOf(ws))
    }

    @Test
    fun inboxWaitingFromInboxReasonsInInboxMode() {
        val ws = workspace(
            pane("a", inbox = "permission"),
            pane("b", inbox = "stuck"),
            pane("c", inbox = "note"),
            pane("d", inbox = "done"),
            pane("e", "asked"),
            inbox = true,
        )
        assertEquals(2, inboxWaitingOf(ws))
    }

    @Test
    fun menuOffersReconnectOnlyWhenItMeansSomething() {
        assertEquals(listOf(MenuAction.Rename, MenuAction.Reconnect, MenuAction.Forget), menuActionsFor(false, LinkState(LinkStatus.Offline)))
        assertEquals(listOf(MenuAction.Rename, MenuAction.Reconnect, MenuAction.Forget), menuActionsFor(false, null))
        assertEquals(listOf(MenuAction.Rename, MenuAction.Forget), menuActionsFor(false, ready))
        assertEquals(listOf(MenuAction.Rename, MenuAction.Forget), menuActionsFor(true, LinkState()))
        assertEquals(listOf(MenuAction.Rename, MenuAction.Forget), menuActionsFor(false, LinkState(LinkStatus.ProtoTooOld)))
    }

    @Test
    fun nextMachineStopsAtTheEnds() {
        val ids = listOf("a", "b", "c")
        assertEquals("c", nextMachineId(ids, "b", 1))
        assertEquals("a", nextMachineId(ids, "b", -1))
        assertNull(nextMachineId(ids, "c", 1))
        assertNull(nextMachineId(ids, "x", 1))
        assertNull(nextMachineId(ids, "a", 0))
    }

    @Test
    fun othersWaitingSkipsTheCurrentMachine() {
        val rows = listOf(SwitchRow("a", "a", ready, 5, true), SwitchRow("b", "b", ready, 2, false), SwitchRow("c", "c", ready, 1, false))
        assertEquals(3, othersWaiting(rows))
    }

    @Test
    fun switchRowsSkipRevokedAndCountNeeds() {
        val machines = listOf(mk("a", "A", 1), mk("b", "B", 2), mk("r", "R", 3, revoked = true))
        val facts = mapOf("b" to MachineFacts(link = ready, tally = PaneTally(panes = 3, needs = 2)))
        val rows = buildSwitchRows(machines, facts, "a")
        assertEquals(listOf("a", "b"), rows.map { it.id })
        assertEquals(listOf(true, false), rows.map { it.current })
        assertEquals(2, rows[1].waiting)
    }

    @Test
    fun calmHidesConnectingForThreeSecondsThenShowsIt() {
        val calm = CalmTracker()
        val connecting = LinkState(LinkStatus.Reconnecting, attempt = 1)
        assertEquals(ready, calm.view("m", ready, 0).link)
        val first = calm.view("m", connecting, 1_000)
        assertEquals(ready, first.link)
        assertEquals(4_000L, first.deadlineMillis)
        assertEquals(ready, calm.view("m", connecting, 3_999).link)
        val late = calm.view("m", connecting, 4_000)
        assertEquals(connecting, late.link)
        assertNull(late.deadlineMillis)
    }

    @Test
    fun calmHidesLinkOnColdStartAndRestartsAfterSettling() {
        val calm = CalmTracker()
        val connecting = LinkState(LinkStatus.Discovering)
        assertNull(calm.view("m", connecting, 0).link)
        assertEquals(ready, calm.view("m", ready, 500).link)
        assertEquals(ready, calm.view("m", connecting, 10_000).link)
        assertEquals(13_000L, calm.view("m", connecting, 10_001).deadlineMillis)
    }

    @Test
    fun calmShowsOfflineAndTerminalAtOnce() {
        val calm = CalmTracker()
        assertEquals(LinkStatus.Offline, calm.view("m", LinkState(LinkStatus.Offline), 0).link?.status)
        assertEquals(LinkStatus.Revoked, calm.view("m", LinkState(LinkStatus.Revoked), 0).link?.status)
    }

    @Test
    fun homeModelBuildsCardsDuplicatesAndStripCount() {
        val machines = listOf(
            mk("a", "Studio", 1, alias = "Desk"),
            mk("b", "Mac", 2),
            mk("dup", "Mac", 2, at = 5),
            mk("r", "Old", 3, revoked = true),
        )
        val facts = mapOf(
            "a" to MachineFacts(link = ready, stale = false, hasWorkspace = true, tally = PaneTally(panes = 4, working = 1, needs = 2, idle = 1), inboxWaiting = 2),
            "b" to MachineFacts(stale = true, hasWorkspace = true, updatedAt = 1797249600_000L, tally = PaneTally(panes = 2), inboxWaiting = 1),
            "r" to MachineFacts(inboxWaiting = 9),
        )
        val model = buildHomeModel(machines, facts, CalmTracker(), 0, ZoneOffset.UTC)
        assertEquals(listOf("a", "b", "r"), model.cards.map { it.id })
        assertEquals("Desk", model.cards[0].title)
        assertEquals("Studio", model.cards[0].originalName)
        assertEquals(CardLine.Panes(4), model.cards[0].line)
        assertEquals(CardLine.OldData("12:00"), model.cards[1].line)
        assertEquals(LinkStatus.Revoked, model.cards[2].link?.status)
        assertEquals(listOf("dup"), model.duplicates.map { it.id })
        assertEquals(3, model.allWaiting)
        assertFalse(model.empty)
    }

    @Test
    fun cardLineIsHiddenUntilWorkspaceArrives() {
        val model = buildHomeModel(listOf(mk("a", "A", 1)), emptyMap(), CalmTracker(), 0)
        assertEquals(CardLine.Hidden, model.cards.single().line)
        assertTrue(buildHomeModel(emptyList(), emptyMap(), CalmTracker(), 0).empty)
    }

    @Test
    fun homeModelReportsEarliestCalmDeadline() {
        val machines = listOf(mk("a", "A", 1), mk("b", "B", 2))
        val facts = mapOf("a" to MachineFacts(link = LinkState(LinkStatus.Discovering)), "b" to MachineFacts(link = LinkState(LinkStatus.Handshaking)))
        val calm = CalmTracker()
        buildHomeModel(machines, mapOf("a" to facts.getValue("a")), calm, 1_000)
        val model = buildHomeModel(machines, facts, calm, 2_000)
        assertEquals(4_000L, model.deadlineMillis)
        assertTrue(model.cards.all { it.link == null })
    }

    @Test
    fun phaseIsOfflineWhenNoMachineIsReadyOrConnecting() {
        val machines = listOf(mk("a", "A", 1), mk("b", "B", 2))
        val facts = mapOf("a" to MachineFacts(link = LinkState(LinkStatus.Offline)), "b" to MachineFacts())
        assertEquals(HomePhase.Offline, buildHomeModel(machines, facts, CalmTracker(0), 0).phase)
    }

    @Test
    fun phaseIsConnectingWhileAnyMachineConnectsAndConnectedWhenOneIsReady() {
        val machines = listOf(mk("a", "A", 1), mk("b", "B", 2))
        val connecting = mapOf("a" to MachineFacts(link = LinkState(LinkStatus.Offline)), "b" to MachineFacts(link = LinkState(LinkStatus.Handshaking)))
        assertEquals(HomePhase.Connecting, buildHomeModel(machines, connecting, CalmTracker(0), 0).phase)
        val one = mapOf("a" to MachineFacts(link = LinkState(LinkStatus.Offline)), "b" to MachineFacts(link = ready))
        assertEquals(HomePhase.Connected, buildHomeModel(machines, one, CalmTracker(0), 0).phase)
    }

    @Test
    fun oldDataLineWaitsForTheCalmGraceBeforeAppearing() {
        val machines = listOf(mk("a", "A", 1))
        val connecting = LinkState(LinkStatus.Reconnecting, attempt = 1)
        fun facts(link: LinkState) = mapOf("a" to MachineFacts(link = link, stale = true, hasWorkspace = true, updatedAt = 1797249600_000L))
        val calm = CalmTracker()
        buildHomeModel(machines, mapOf("a" to MachineFacts(link = ready, hasWorkspace = true)), calm, 0, ZoneOffset.UTC)
        val early = buildHomeModel(machines, facts(connecting), calm, 1_000, ZoneOffset.UTC)
        assertTrue(early.cards.single().line !is CardLine.OldData)
        val late = buildHomeModel(machines, facts(connecting), calm, 5_000, ZoneOffset.UTC)
        assertEquals(CardLine.OldData("12:00"), late.cards.single().line)
    }
}
