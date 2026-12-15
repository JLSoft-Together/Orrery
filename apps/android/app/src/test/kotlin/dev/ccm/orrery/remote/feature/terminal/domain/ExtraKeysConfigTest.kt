package dev.ccm.orrery.remote.feature.terminal.domain

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ExtraKeysConfigTest {
    @Test
    fun agentAndShellPanesGetDifferentDefaults() {
        assertEquals(PaneKeyKind.Agent, PaneKeyKind.of("claude"))
        assertEquals(PaneKeyKind.Agent, PaneKeyKind.of("codex"))
        assertEquals(PaneKeyKind.Shell, PaneKeyKind.of(null))
        assertEquals(PaneKeyKind.Shell, PaneKeyKind.of("bash"))
        assertEquals(ExtraKey.SCROLLING, ExtraKeysConfig.defaults(PaneKeyKind.Agent))
        assertTrue(ExtraKey.CtrlD in ExtraKeysConfig.defaults(PaneKeyKind.Shell))
        assertFalse(ExtraKey.CtrlD in ExtraKeysConfig.defaults(PaneKeyKind.Agent))
        assertTrue(ExtraKey.Esc in ExtraKeysConfig.defaults(PaneKeyKind.Shell))
        assertTrue(ExtraKey.CtrlC in ExtraKeysConfig.defaults(PaneKeyKind.Agent))
    }

    @Test
    fun resolveKeepsOrderDropsUnknownDuplicatesAndFixedKeys() {
        val keys = ExtraKeysConfig.resolve(PaneKeyKind.Agent, listOf("tab", "nope", "esc", "tab", "up", "enter", "pipe"))
        assertEquals(listOf(ExtraKey.Tab, ExtraKey.Esc, ExtraKey.Pipe), keys)
    }

    @Test
    fun emptyOrMissingSavedFallsBackToDefaults() {
        assertEquals(ExtraKeysConfig.AGENT_DEFAULT, ExtraKeysConfig.resolve(PaneKeyKind.Agent, null))
        assertEquals(ExtraKeysConfig.SHELL_DEFAULT, ExtraKeysConfig.resolve(PaneKeyKind.Shell, emptyList()))
        assertEquals(ExtraKeysConfig.SHELL_DEFAULT, ExtraKeysConfig.resolve(PaneKeyKind.Shell, listOf("up", "bogus")))
    }

    @Test
    fun encodeDecodeRoundTrips() {
        val keys = listOf(ExtraKey.Esc, ExtraKey.CtrlC, ExtraKey.Home)
        val raw = ExtraKeysConfig.encode(keys)
        assertEquals("esc,ctrl-c,home", raw)
        assertEquals(keys, ExtraKeysConfig.resolve(PaneKeyKind.Agent, ExtraKeysConfig.decode(raw)))
        assertNull(ExtraKeysConfig.decode(null))
        assertEquals(listOf("a", "b"), ExtraKeysConfig.decode(" a, ,b "))
    }

    @Test
    fun toggleAddsAtEndAndNeverRemovesTheLastKey() {
        val one = listOf(ExtraKey.Esc)
        assertEquals(one, ExtraKeysConfig.toggle(one, ExtraKey.Esc))
        assertEquals(listOf(ExtraKey.Esc, ExtraKey.Tab), ExtraKeysConfig.toggle(one, ExtraKey.Tab))
        assertEquals(listOf(ExtraKey.Tab), ExtraKeysConfig.toggle(listOf(ExtraKey.Esc, ExtraKey.Tab), ExtraKey.Esc))
    }

    @Test
    fun moveSwapsWithinBoundsOnly() {
        val keys = listOf(ExtraKey.Esc, ExtraKey.Tab, ExtraKey.Alt)
        assertEquals(listOf(ExtraKey.Tab, ExtraKey.Esc, ExtraKey.Alt), ExtraKeysConfig.move(keys, ExtraKey.Esc, 1))
        assertEquals(keys, ExtraKeysConfig.move(keys, ExtraKey.Esc, -1))
        assertEquals(keys, ExtraKeysConfig.move(keys, ExtraKey.Alt, 1))
        assertEquals(keys, ExtraKeysConfig.move(keys, ExtraKey.CtrlC, 1))
    }

    @Test
    fun availableListsTheRestWithoutFixedArrows() {
        val rest = ExtraKeysConfig.available(ExtraKey.SCROLLING)
        assertFalse(ExtraKey.Up in rest)
        assertFalse(ExtraKey.Esc in rest)
        assertTrue(ExtraKey.Home in rest)
        assertEquals(ExtraKey.CHOOSABLE.size - ExtraKey.SCROLLING.size, rest.size)
    }

    @Test
    fun onlyArrowsAndEditingKeysRepeat() {
        val repeating = ExtraKey.entries.filter { it.repeats }
        assertTrue(ExtraKey.FIXED.filter { it != ExtraKey.Enter }.all { it in repeating })
        assertFalse(ExtraKey.Esc in repeating)
        assertFalse(ExtraKey.CtrlC in repeating)
        assertFalse(ExtraKey.Enter in repeating)
    }

    @Test
    fun repeatPlanStartsSlowThenSpeedsUp() {
        val plan = RepeatPlan.Default
        assertEquals(400L, plan.firstDelayMillis)
        assertTrue(plan.delayAfter(1) > plan.delayAfter(7))
        assertTrue(plan.delayAfter(7) > plan.delayAfter(50))
        assertEquals(plan.delayAfter(50), plan.delayAfter(500))
    }

    @Test
    fun everyKeyHasAUniqueIdAndOneWayToSend() {
        assertEquals(ExtraKey.entries.size, ExtraKey.entries.map { it.id }.toSet().size)
        for (key in ExtraKey.entries) {
            if (key.modifier) continue
            assertTrue("${key.id} has no payload", key.key != null || key.text != null)
        }
    }

    @Test
    fun layoutReservesRoomForTheEditButton() {
        val plain = ExtraKeysLayout.of(360f, ExtraKey.SCROLLING)
        val withTail = ExtraKeysLayout.of(360f, ExtraKey.SCROLLING, tail = 50f)
        assertTrue(withTail.listWidth >= plain.listWidth)
        assertTrue(ExtraKeysLayout.of(400f, ExtraKeysConfig.SHELL_DEFAULT, tail = 50f).more)
    }
}
