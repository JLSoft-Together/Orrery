package dev.ccm.orrery.remote.feature.quickcmd

import dev.ccm.orrery.remote.feature.prompts.domain.SavedPrompt
import dev.ccm.orrery.remote.feature.quickcmd.data.decodePins
import dev.ccm.orrery.remote.feature.quickcmd.data.encodePins
import dev.ccm.orrery.remote.feature.quickcmd.domain.expandCommand
import dev.ccm.orrery.remote.feature.quickcmd.domain.isQuick
import dev.ccm.orrery.remote.feature.quickcmd.domain.pinnedFirst
import dev.ccm.orrery.remote.feature.quickcmd.domain.prunePins
import dev.ccm.orrery.remote.feature.quickcmd.domain.quickCommands
import dev.ccm.orrery.remote.feature.quickcmd.domain.quickValues
import dev.ccm.orrery.remote.feature.quickcmd.domain.singleLine
import dev.ccm.orrery.remote.feature.quickcmd.domain.togglePin
import dev.ccm.orrery.remote.feature.quickcmd.domain.variablesOf
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class QuickCmdDomainTest {
    private fun cmd(id: String, kind: String? = "command") = SavedPrompt(id, "t$id", "body$id", kind = kind)

    @Test
    fun onlyKindCommandIsQuick() {
        assertTrue(cmd("1").isQuick())
        assertFalse(cmd("2", null).isQuick())
        assertFalse(cmd("3", "note").isQuick())
        assertEquals(listOf("1"), quickCommands(listOf(cmd("1"), cmd("2", null))).map { it.id })
    }

    @Test
    fun expandsKnownVariablesAndReportsTheMissingOnes() {
        val out = expandCommand("git checkout {branch} && open {file} {file}", mapOf("branch" to "main"))
        assertEquals("git checkout main && open {file} {file}", out.text)
        assertEquals(listOf("file"), out.missing)
    }

    @Test
    fun blankValueCountsAsMissingAndValuesAreTrimmed() {
        val out = expandCommand("echo {a} {b}", mapOf("a" to "  x ", "b" to "  "))
        assertEquals("echo x {b}", out.text)
        assertEquals(listOf("b"), out.missing)
    }

    @Test
    fun commandWithoutVariablesIsUntouchedAndPlainBracesStay() {
        val out = expandCommand("awk '{print 1}' f", emptyMap())
        assertEquals("awk '{print 1}' f", out.text)
        assertTrue(out.missing.isEmpty())
    }

    @Test
    fun multiLineBodyBecomesOneLineSoNothingRunsBehindTheOwnersBack() {
        assertEquals("cd app && ls", singleLine("cd app\n  && ls\r\n"))
        assertEquals("a b", expandCommand("a\nb", emptyMap()).text)
    }

    @Test
    fun variablesAreListedOnceInOrder() {
        assertEquals(listOf("b", "a"), variablesOf("{b} {a} {b}"))
    }

    @Test
    fun branchComesFromThePaneAndOverridesRememberedValue() {
        assertEquals("dev", quickValues("dev", mapOf("branch" to "old", "file" to "x"))["branch"])
        assertEquals("old", quickValues(null, mapOf("branch" to "old"))["branch"])
        assertNull(quickValues("  ", emptyMap())["branch"])
    }

    @Test
    fun pinnedGoFirstKeepingOrderAndToggleAndPrune() {
        val items = listOf(cmd("1"), cmd("2"), cmd("3"))
        assertEquals(listOf("3", "1", "2"), pinnedFirst(items, setOf("3")).map { it.id })
        assertEquals(setOf("1", "2"), togglePin(setOf("1"), "2"))
        assertEquals(setOf("1"), togglePin(setOf("1", "2"), "2"))
        assertEquals(setOf("1"), prunePins(setOf("1", "gone"), items))
    }

    @Test
    fun pinsRoundTripThroughPrefsText() {
        assertNull(encodePins(emptySet()))
        assertEquals(setOf("a", "b"), decodePins(encodePins(setOf("a", "b"))))
        assertTrue(decodePins(null).isEmpty())
        assertEquals(setOf("a"), decodePins("a\n\n"))
    }
}
