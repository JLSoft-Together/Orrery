package dev.ccm.orrery.remote.feature.pairing.ui

import app.cash.turbine.test
import dev.ccm.orrery.remote.feature.pairing.domain.PairRequest
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.pairing.PairFailure
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class PairViewModelTest {
    @Before
    fun setUp() = Dispatchers.setMain(UnconfinedTestDispatcher())

    @After
    fun tearDown() = Dispatchers.resetMain()

    @Test
    fun scanShowsTheRouteThenSucceedsAndStartsTheHost() = runTest {
        val gateway = FakeGateway().apply { hold = CompletableDeferred() }
        val vm = PairViewModel(gateway, null)
        vm.state.test {
            assertEquals(PairUiState(), awaitItem())
            vm.onScanned("  $LAN_QR ")
            assertEquals(PairUiState(pairing = true, route = LinkRoute.Lan), expectMostRecentItem())
            gateway.listener!!(LinkRoute.Relay)
            assertEquals(LinkRoute.Relay, awaitItem().route)
            gateway.hold!!.complete(Unit)
            val done = expectMostRecentItem()
            assertEquals(PairPhase.Success("machine-x"), done.phase)
            assertFalse(done.pairing)
        }
        assertEquals(listOf(LAN_QR), gateway.codes)
        assertEquals(listOf("machine-x"), gateway.paired)
    }

    @Test
    fun failureShowsTheReasonIgnoresTheSameCodeAndRetries() = runTest {
        val gateway = FakeGateway().apply { failure = PairFailure.Network }
        val vm = PairViewModel(gateway, null)
        vm.onScanned(LAN_QR)
        assertEquals(PairFailure.Network, vm.state.value.failure)
        assertTrue(vm.state.value.canRetry)
        vm.onScanned(LAN_QR)
        assertEquals(1, gateway.codes.size)
        gateway.failure = null
        vm.retry()
        assertEquals(2, gateway.codes.size)
        assertEquals(PairPhase.Success("machine-x"), vm.state.value.phase)
    }

    @Test
    fun deepLinkAsksFirstThenPairsOnConfirm() = runTest {
        val gateway = FakeGateway()
        val vm = PairViewModel(gateway, PairRequest(LAN_QR, fromShell = false, fromLink = true))
        val confirm = vm.state.value.phase as PairPhase.Confirm
        assertEquals("Studio PC", confirm.info.machineName)
        assertFalse(confirm.info.blocked)
        assertTrue(gateway.codes.isEmpty())
        vm.onScanned(LAN_QR)
        assertTrue(gateway.codes.isEmpty())
        vm.confirm()
        assertEquals(listOf(LAN_QR), gateway.codes)
        assertEquals(PairPhase.Success("machine-x"), vm.state.value.phase)
    }

    @Test
    fun blockedLinkCannotPairAndCancelCloses() = runTest {
        val gateway = FakeGateway(phone = listOf("10.9.9.9"))
        val vm = PairViewModel(gateway, PairRequest(LAN_QR, fromShell = false, fromLink = true))
        assertTrue((vm.state.value.phase as PairPhase.Confirm).info.blocked)
        vm.confirm()
        assertTrue(gateway.codes.isEmpty())
        vm.cancel()
        assertEquals(PairPhase.Closed, vm.state.value.phase)
    }

    @Test
    fun confirmFailureStaysOnTheSheetWithTheReason() = runTest {
        val gateway = FakeGateway().apply { failure = PairFailure.Expired }
        val vm = PairViewModel(gateway, PairRequest(LAN_QR, fromShell = true))
        vm.confirm()
        val state = vm.state.value
        assertTrue(state.phase is PairPhase.Confirm)
        assertEquals(PairFailure.Expired, state.failure)
        assertFalse(state.pairing)
    }

    @Test
    fun undecodableLinkIsInvalidAndNeverPairs() = runTest {
        val gateway = FakeGateway()
        val vm = PairViewModel(gateway, PairRequest("bad", fromShell = true))
        assertEquals(PairPhase.Invalid, vm.state.value.phase)
        vm.confirm()
        assertTrue(gateway.codes.isEmpty())
    }

    @Test
    fun pastedLinkIsParsedAndBadTextNeverPairs() = runTest {
        val gateway = FakeGateway().apply { failure = PairFailure.BadQr }
        val vm = PairViewModel(gateway, null)
        assertFalse(vm.submitPaste("   "))
        assertFalse(vm.submitPaste(" orrery://pair?a=1&b=2 "))
        assertTrue(gateway.codes.isEmpty())
        assertTrue(vm.submitPaste(" Link: orrery-remote://pair?q=eyJhIjoxfQ%3D%3D "))
        assertEquals(listOf("eyJhIjoxfQ=="), gateway.codes)
        assertEquals(PairFailure.BadQr, vm.state.value.failure)
    }
}
