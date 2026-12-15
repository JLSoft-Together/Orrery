package dev.ccm.orrery.remote.feature.outbox

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewModelScope
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.outbox.domain.OUTBOX_TTL_MILLIS
import dev.ccm.orrery.remote.feature.outbox.domain.PendingItem
import dev.ccm.orrery.remote.feature.outbox.domain.PendingKind
import dev.ccm.orrery.remote.feature.outbox.domain.StoredState
import dev.ccm.orrery.remote.feature.outbox.ui.OutboxViewModel
import dev.ccm.orrery.remote.feature.outbox.ui.PendingActions
import dev.ccm.orrery.remote.feature.outbox.ui.PendingList
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@OptIn(ExperimentalCoroutinesApi::class)
class OutboxViewModelTest {
    @After
    fun tearDown() = Dispatchers.resetMain()

    @Test
    fun itemsFollowStateAgeAndRoleAndTick() = runTest {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val store = MemoryOutboxStore()
        val source = FakeOutboxSource()
        store.add("m", "p1", 0, "one", 0)
        val held = store.add("m", "p1", 0, "two", 0)
        store.setState(held, StoredState.Held)
        val vm = OutboxViewModel("m", "p1", store, source, { testScheduler.currentTime }, tickMillis = 60_000)
        vm.items.launchIn(backgroundScope)
        runCurrent()
        assertEquals(listOf(PendingKind.Waiting, PendingKind.Held), vm.items.value.map { it.kind })
        source.state.value = source.state.value.copy(role = DeviceRole.View)
        runCurrent()
        assertEquals(PendingKind.NeedsRole, vm.items.value.first().kind)
        source.state.value = source.state.value.copy(role = DeviceRole.Full)
        advanceTimeBy(OUTBOX_TTL_MILLIS + 60_000)
        runCurrent()
        assertEquals(PendingKind.Expired, vm.items.value.first().kind)
        vm.viewModelScope.cancel()
    }

    @Test
    fun takeReturnsTheTextAndRemovesItWhileDiscardJustRemoves() = runTest {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val store = MemoryOutboxStore()
        val a = store.add("m", "p1", 0, "edit me", 0)
        val b = store.add("m", "p1", 0, "drop me", 0)
        val vm = OutboxViewModel("m", "p1", store, FakeOutboxSource(), { 0 })
        var got: String? = null
        vm.take(a) { got = it }
        vm.discard(b)
        runCurrent()
        assertEquals("edit me", got)
        assertTrue(store.rows.value.isEmpty())
        vm.viewModelScope.cancel()
    }

    @Test
    fun sendAnywayOnlyAppliesToHeldOrFailed() = runTest {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val store = MemoryOutboxStore()
        val a = store.add("m", "p1", 0, "waiting", 0)
        val b = store.add("m", "p1", 0, "held", 0)
        store.setState(b, StoredState.Held)
        val vm = OutboxViewModel("m", "p1", store, FakeOutboxSource(), { 0 })
        vm.sendAnyway(PendingItem(a, "waiting", PendingKind.Waiting, 0))
        vm.sendAnyway(PendingItem(b, "held", PendingKind.Held, 0))
        runCurrent()
        assertEquals(listOf(StoredState.Queued, StoredState.Forced), store.rows.value.map { it.state })
        vm.viewModelScope.cancel()
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class OutboxUiTest {
    @get:Rule
    val rule = createComposeRule()

    private val log = mutableListOf<String>()
    private val actions = PendingActions({ log += "edit${it.id}" }, { log += "drop${it.id}" }, { log += "force${it.id}" })

    private val items = listOf(
        PendingItem(1, "run the tests again", PendingKind.Waiting, 0),
        PendingItem(2, "continue with the refactor", PendingKind.Held, 0),
        PendingItem(3, "git status", PendingKind.Failed, 0),
        PendingItem(4, "a very old message that expired while the phone was offline and must not be sent", PendingKind.Expired, 0),
    )

    @Test
    fun everyCardCanBeEditedAndCancelledButOnlyHeldAndFailedCanBeForced() {
        rule.setContent { OrreryTheme(darkTheme = false) { PendingList(items, actions) } }
        rule.onNodeWithTag("outbox-item-1").assertIsDisplayed()
        rule.onNodeWithTag("outbox-edit-1").performClick()
        rule.onNodeWithTag("outbox-cancel-2").performClick()
        rule.onNodeWithTag("outbox-force-2").performClick()
        rule.onNodeWithTag("outbox-force-3").performClick()
        assertEquals(listOf("edit1", "drop2", "force2", "force3"), log)
        listOf(1L, 4L).forEach { assertTrue(rule.onAllNodes(hasTestTag("outbox-force-$it")).fetchSemanticsNodes().isEmpty()) }
    }

    @Test
    fun emptyListRendersNothing() {
        rule.setContent { OrreryTheme(darkTheme = false) { PendingList(emptyList(), actions) } }
        assertTrue(rule.onAllNodes(hasTestTag("outbox-list")).fetchSemanticsNodes().isEmpty())
    }
}

abstract class OutboxShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(dark: Boolean) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            OrreryTheme(darkTheme = dark) { Screen() }
        }
        rule.mainClock.advanceTimeBy(500)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/outbox_${mode}_$suffix.png")
    }

    @Composable
    private fun Screen() {
        val items = listOf(
            PendingItem(1, "run the tests again", PendingKind.Waiting, 0),
            PendingItem(2, "continue with the refactor", PendingKind.Held, 0),
            PendingItem(3, "git status", PendingKind.Failed, 0),
            PendingItem(4, "an old message that expired while offline", PendingKind.Expired, 0),
        )
        Column(Modifier.fillMaxSize().background(Orrery.colors.canvas).padding(12.dp)) {
            PendingList(items, PendingActions({}, {}, {}))
        }
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class OutboxShotsEnTest : OutboxShots("en") {
    @Test fun light() = shoot(false)

    @Test fun dark() = shoot(true)
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h640dp-xxhdpi")
class OutboxShotsViTest : OutboxShots("vi") {
    @Test fun light() = shoot(false)
}
