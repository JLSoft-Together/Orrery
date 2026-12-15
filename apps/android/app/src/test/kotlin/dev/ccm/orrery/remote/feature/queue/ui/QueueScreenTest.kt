package dev.ccm.orrery.remote.feature.queue.ui

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeLeft
import androidx.compose.ui.test.swipeRight
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.feature.queue.FakeQueueSource
import dev.ccm.orrery.remote.feature.queue.QUEUE_OFFLINE
import dev.ccm.orrery.remote.feature.queue.helloOf
import dev.ccm.orrery.remote.feature.queue.menuJson
import dev.ccm.orrery.remote.feature.queue.paneJson
import dev.ccm.orrery.remote.feature.queue.queueFeed
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestCoroutineScheduler
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.JsonObject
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
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class QueueScreenTest {
    @get:Rule
    val rule = createComposeRule()

    private val scheduler = TestCoroutineScheduler()
    private val opened = mutableListOf<String>()

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun show(vararg panes: JsonObject, hello: JsonObject = helloOf()): FakeQueueSource {
        Dispatchers.setMain(StandardTestDispatcher(scheduler))
        val source = FakeQueueSource(queueFeed(*panes, hello = hello))
        val vm = QueueViewModel("m", source, AppClock { scheduler.currentTime })
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                QueueScreen(vm, onBack = {}, onOpenPane = { card, _ -> opened += card.key })
            }
        }
        settle()
        return source
    }

    private fun settle(millis: Long = 0) {
        if (millis > 0) scheduler.advanceTimeBy(millis)
        scheduler.runCurrent()
        rule.waitForIdle()
    }

    @Test
    fun showsTheOldestCardWithCounterHintAndChoices() {
        show(
            paneJson("late", since = "2026-11-27T10:30:00Z", menu = menuJson("s1")),
            paneJson("old", since = "2026-11-27T09:00:00Z", menu = menuJson("s2")),
        )
        rule.onNodeWithText("pane old").assertIsDisplayed()
        rule.onNodeWithTag("queue-counter").assertIsDisplayed()
        rule.onNodeWithText("1 / 2").assertIsDisplayed()
        rule.onNodeWithTag("queue-menu-1").assertIsDisplayed()
        rule.onNodeWithTag("queue-hint").assertIsDisplayed()
    }

    @Test
    fun undoWithinThreeSecondsSendsNothingAndTheCardComesBack() {
        val source = show(paneJson("a", menu = menuJson("s1")))
        rule.onNodeWithTag("queue-menu-1").performClick()
        settle()
        rule.onNodeWithTag("queue-pending").assertIsDisplayed()
        rule.onNodeWithTag("menu-undo").assertIsDisplayed()
        settle(1_000)
        rule.onNodeWithTag("toast-action").performClick()
        settle(4_000)
        assertTrue(source.fake.sent("ws.menu").isEmpty())
        rule.onNodeWithTag("queue-menu-1").assertIsDisplayed()
    }

    @Test
    fun waitingThreeSecondsSendsTheChoiceOnce() {
        val source = show(paneJson("a", menu = menuJson("s1")))
        rule.onNodeWithTag("queue-menu-2").performClick()
        settle()
        settle(2_000)
        assertTrue(source.fake.sent("ws.menu").isEmpty())
        settle(1_200)
        assertEquals(1, source.fake.sent("ws.menu").size)
        rule.onNodeWithTag("queue-sent").assertIsDisplayed()
    }

    @Test
    fun snoozeHidesTheCardAndMovesToTheNextOne() {
        val source = show(paneJson("a", menu = menuJson("s1")), paneJson("b", menu = menuJson("s2")))
        rule.onNodeWithTag("queue-snooze").performClick()
        settle()
        rule.onNodeWithTag("queue-snooze-60").performClick()
        settle()
        assertEquals(1, source.fake.sent("ws.snooze").size)
        rule.onNodeWithTag("queue-snoozed").assertIsDisplayed()
        rule.onNodeWithTag("queue-undo-snooze").assertIsDisplayed()
        settle(5_500)
        rule.onNodeWithText("pane b").assertIsDisplayed()
    }

    @Test
    fun swipeLeftSkipsAndSwipeRightSnoozesFifteenMinutes() {
        val source = show(paneJson("a", menu = menuJson("s1")), paneJson("b", menu = menuJson("s2")))
        rule.onNodeWithTag("queue-card").performTouchInput { swipeLeft() }
        settle()
        rule.onNodeWithText("pane b").assertIsDisplayed()
        assertTrue(source.fake.calls.isEmpty())
        rule.onNodeWithTag("queue-card").performTouchInput { swipeRight() }
        settle()
        assertEquals(1, source.fake.sent("ws.snooze").size)
    }

    @Test
    fun feedChangesAloneSendNothing() {
        val source = show(paneJson("a", menu = menuJson("s1")))
        repeat(4) { i ->
            source.feed.value = queueFeed(paneJson("a", menu = menuJson("s${i + 2}")))
            settle(1_000)
        }
        source.feed.value = queueFeed(paneJson("a", rail = "working"))
        settle(10_000)
        assertTrue(source.fake.calls.isEmpty())
    }

    @Test
    fun withoutTheCapThereIsNoSnoozeAndNoReplyBox() {
        show(paneJson("a", question = "Name?"), hello = helloOf(cap = false))
        rule.onNodeWithTag("queue-no-choice").assertIsDisplayed()
        rule.onNodeWithTag("queue-snooze").assertDoesNotExist()
        rule.onNodeWithTag("queue-reply").assertDoesNotExist()
        rule.onNodeWithTag("queue-skip").assertIsDisplayed()
    }

    @Test
    fun aTextQuestionHasAReplyBoxThatSendsWsReplyOnTap() {
        val source = show(paneJson("a", question = "Which branch?"))
        rule.onNodeWithTag("queue-send").assertIsNotEnabled()
        rule.onNodeWithTag("queue-reply").performTextInput("main")
        settle()
        assertTrue(source.fake.calls.isEmpty())
        rule.onNodeWithTag("queue-send").performClick()
        settle()
        assertEquals(1, source.fake.sent("ws.reply").size)
    }

    @Test
    fun anEmptyQueueSaysAllDone() {
        show(paneJson("a", rail = "idle"))
        rule.onNodeWithTag("queue-done").assertIsDisplayed()
        rule.onNodeWithTag("queue-back").assertIsDisplayed()
    }

    @Test
    fun offlineBeforeTheFirstSyncShowsLoadingNotAllDone() {
        Dispatchers.setMain(StandardTestDispatcher(scheduler))
        val source = FakeQueueSource(queueFeed(paneJson("a", menu = menuJson("s1")), link = QUEUE_OFFLINE, stale = true))
        val vm = QueueViewModel("m", source, AppClock { scheduler.currentTime })
        rule.setContent { OrreryTheme(darkTheme = false) { QueueScreen(vm, onBack = {}, onOpenPane = { _, _ -> }) } }
        settle()
        rule.onNodeWithTag("queue-loading").assertIsDisplayed()
        rule.onNodeWithTag("queue-done").assertDoesNotExist()
    }

    @Test
    fun openPaneButtonHandsTheCardToTheCaller() {
        show(paneJson("a", menu = menuJson("s1")))
        rule.onNodeWithTag("queue-open-pane").performClick()
        settle()
        assertEquals(listOf("a"), opened)
    }
}
