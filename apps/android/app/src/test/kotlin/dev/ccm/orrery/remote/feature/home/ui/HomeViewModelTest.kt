package dev.ccm.orrery.remote.feature.home.ui

import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.feature.home.domain.CardLine
import dev.ccm.orrery.remote.feature.home.domain.MachineFacts
import dev.ccm.orrery.remote.feature.home.domain.PaneTally
import dev.ccm.orrery.remote.feature.home.domain.mk
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class HomeViewModelTest {
    private val ready = LinkState(LinkStatus.Ready, LinkRoute.Lan)

    @After
    fun tearDown() = kotlinx.coroutines.Dispatchers.resetMain()

    private fun TestScope.vm(source: FakeHomeSource): HomeViewModel {
        val dispatcher = StandardTestDispatcher(testScheduler)
        kotlinx.coroutines.Dispatchers.setMain(dispatcher)
        return HomeViewModel(source, AppClock { testScheduler.currentTime }, java.time.ZoneOffset.UTC, work = dispatcher)
    }

    private fun TestScope.model(vm: HomeViewModel): () -> HomeUiState {
        var last: HomeUiState = HomeUiState.Loading
        vm.state.onEach { last = it }.launchIn(backgroundScope)
        runCurrent()
        return { last }
    }

    private fun HomeUiState.cards() = (this as HomeUiState.Loaded).model.cards

    @Test
    fun startsLoadingThenShowsMachinesFromCache() = runTest {
        val source = FakeHomeSource(listOf(mk("a", "A", 1)))
        source.facts.value = mapOf("a" to MachineFacts(hasWorkspace = true, tally = PaneTally(panes = 3)))
        val vm = vm(source)
        assertEquals(HomeUiState.Loading, vm.state.value)
        val state = model(vm)
        assertEquals(CardLine.Panes(3), state().cards().single().line)
        assertTrue("load" in source.calls)
    }

    @Test
    fun loadFailureStillLeavesLoading() = runTest {
        val source = FakeHomeSource().also { it.loadFails = true }
        val state = model(vm(source))
        assertTrue(state() is HomeUiState.Loaded)
    }

    @Test
    fun emptyMachinesGiveEmptyModel() = runTest {
        val state = model(vm(FakeHomeSource()))
        assertTrue((state() as HomeUiState.Loaded).model.empty)
    }

    @Test
    fun openCallsSourceAndThenNavigates() = runTest {
        val source = FakeHomeSource(listOf(mk("a", "A", 1)))
        val vm = vm(source)
        var navigated = 0
        vm.open("a") { navigated++ }
        assertEquals(1, navigated)
        runCurrent()
        assertTrue("open:a" in source.calls)
    }

    @Test
    fun menuActionsReachTheSource() = runTest {
        val source = FakeHomeSource(listOf(mk("a", "A", 1), mk("b", "B", 2)))
        val vm = vm(source)
        val state = model(vm)
        vm.rename("a", "Desk")
        vm.reconnect("b")
        vm.retryNow("b")
        vm.forget("b")
        runCurrent()
        assertTrue(source.calls.containsAll(listOf("rename:a:Desk", "reconnect:b", "retry:b", "forget:b")))
        assertEquals(listOf("Desk"), state().cards().map { it.title })
    }

    @Test
    fun forgetAllRemovesEveryDuplicateThenSignals() = runTest {
        val source = FakeHomeSource(listOf(mk("a", "A", 1), mk("b", "A", 1, at = 5), mk("c", "A", 1, at = 4)))
        val vm = vm(source)
        val state = model(vm)
        assertEquals(2, (state() as HomeUiState.Loaded).model.duplicates.size)
        var done = false
        vm.forgetAll(listOf("b", "c")) { done = true }
        runCurrent()
        assertTrue(done)
        assertEquals(listOf("a"), source.machines.value.map { it.id })
    }

    @Test
    fun reconnectingShowsOnlyAfterTheThreeSecondDeadline() = runTest {
        val source = FakeHomeSource(listOf(mk("a", "A", 1)))
        source.facts.value = mapOf("a" to MachineFacts(link = ready, stale = false, hasWorkspace = true))
        val state = model(vm(source))
        assertEquals(LinkStatus.Ready, state().cards().single().link?.status)
        source.facts.value = mapOf("a" to MachineFacts(link = LinkState(LinkStatus.Reconnecting, attempt = 1), hasWorkspace = true))
        runCurrent()
        assertEquals(LinkStatus.Ready, state().cards().single().link?.status)
        assertEquals(false, state().cards().single().showsBanner)
        advanceTimeBy(2_900)
        assertEquals(LinkStatus.Ready, state().cards().single().link?.status)
        advanceTimeBy(200)
        runCurrent()
        assertEquals(LinkStatus.Reconnecting, state().cards().single().link?.status)
        assertTrue(state().cards().single().showsBanner)
    }

    @Test
    fun recoveringInsideTheGraceNeverFlashesReconnecting() = runTest {
        val source = FakeHomeSource(listOf(mk("a", "A", 1)))
        source.facts.value = mapOf("a" to MachineFacts(link = ready))
        val seen = mutableListOf<LinkStatus?>()
        val vm = vm(source)
        vm.state.onEach { s -> (s as? HomeUiState.Loaded)?.let { seen += it.model.cards.single().link?.status } }.launchIn(backgroundScope)
        runCurrent()
        source.facts.value = mapOf("a" to MachineFacts(link = LinkState(LinkStatus.Handshaking)))
        runCurrent()
        advanceTimeBy(1_000)
        source.facts.value = mapOf("a" to MachineFacts(link = ready))
        advanceTimeBy(5_000)
        runCurrent()
        assertTrue(seen.none { it == LinkStatus.Handshaking })
        assertEquals(LinkStatus.Ready, seen.last())
    }

    @Test
    fun coldStartHidesConnectingPill() = runTest {
        val source = FakeHomeSource(listOf(mk("a", "A", 1)))
        source.facts.value = mapOf("a" to MachineFacts(link = LinkState(LinkStatus.Discovering)))
        val state = model(vm(source))
        assertNull(state().cards().single().link)
    }
}
