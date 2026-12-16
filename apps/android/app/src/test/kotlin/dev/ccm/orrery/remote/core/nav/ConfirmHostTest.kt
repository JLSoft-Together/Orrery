package dev.ccm.orrery.remote.core.nav

import dev.ccm.orrery.remote.remote.store.ConfirmAsk
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ConfirmHostTest {
    private fun ask(cid: String) = ConfirmAsk(cid, "Delete branch?", null, "Delete", "Cancel", 1_000L)

    @Test
    fun pendingConfirmOnAnyMachineIsFound() {
        val found = firstPendingConfirm(mapOf("a" to emptyList(), "b" to listOf(ask("c1"), ask("c2"))))
        assertEquals("b", found?.machineId)
        assertEquals(listOf("c1", "c2"), found?.asks?.map { it.cid })
    }

    @Test
    fun nothingPendingGivesNull() {
        assertNull(firstPendingConfirm(emptyMap()))
        assertNull(firstPendingConfirm(mapOf("a" to emptyList())))
    }
}

class ConfirmFailureTest {
    @org.junit.Test
    fun successHasNoFailure() = kotlinx.coroutines.test.runTest {
        org.junit.Assert.assertNull(confirmFailure { })
    }

    @org.junit.Test
    fun roleDeniedMapsToRoleMessage() = kotlinx.coroutines.test.runTest {
        val failure = confirmFailure { throw dev.ccm.orrery.remote.remote.wire.RemoteCommandException("denied", "role") }
        org.junit.Assert.assertEquals(dev.ccm.orrery.remote.remote.command.errorMessage("denied", true), failure)
    }

    @org.junit.Test
    fun otherErrorsMapToInternal() = kotlinx.coroutines.test.runTest {
        org.junit.Assert.assertEquals(dev.ccm.orrery.remote.remote.command.errorMessage("internal"), confirmFailure { error("x") })
    }

    @org.junit.Test
    fun picksTheMachineThatAsked() {
        val ask = dev.ccm.orrery.remote.remote.store.ConfirmAsk("c", "t", null, "ok", "no", 0L)
        org.junit.Assert.assertEquals("b", firstPendingConfirm(linkedMapOf("a" to emptyList(), "b" to listOf(ask), "c" to listOf(ask)))?.machineId)
    }
}
