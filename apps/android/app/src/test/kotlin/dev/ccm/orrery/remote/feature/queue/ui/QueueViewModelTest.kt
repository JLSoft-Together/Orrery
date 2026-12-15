package dev.ccm.orrery.remote.feature.queue.ui

import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.feature.queue.FakeQueueSource
import dev.ccm.orrery.remote.feature.queue.QUEUE_OFFLINE
import dev.ccm.orrery.remote.feature.queue.QUEUE_READY
import dev.ccm.orrery.remote.feature.queue.helloOf
import dev.ccm.orrery.remote.feature.queue.menuJson
import dev.ccm.orrery.remote.feature.queue.paneJson
import dev.ccm.orrery.remote.feature.queue.queueFeed
import dev.ccm.orrery.remote.feature.queue.domain.QueuePhase
import dev.ccm.orrery.remote.R
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class QueueViewModelTest {
    @After
    fun tearDown() = kotlinx.coroutines.Dispatchers.resetMain()

    private class Probe(val vm: QueueViewModel, val source: FakeQueueSource) {
        val toasts = mutableListOf<UiText>()
        val ui: QueueUi get() = vm.ui.value
        val card: QueueCardUi get() = ui.current!!
    }

    private fun TestScope.probe(source: FakeQueueSource): Probe {
        kotlinx.coroutines.Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val vm = QueueViewModel("m", source, AppClock { testScheduler.currentTime })
        val probe = Probe(vm, source)
        vm.runner.toasts.onEach { probe.toasts += it.text }.launchIn(backgroundScope)
        runCurrent()
        return probe
    }

    private fun TestScope.probe(vararg panes: kotlinx.serialization.json.JsonObject, hello: kotlinx.serialization.json.JsonObject = helloOf()) =
        probe(FakeQueueSource(queueFeed(*panes, hello = hello)))

    private fun Probe.emit(vararg panes: kotlinx.serialization.json.JsonObject, hello: kotlinx.serialization.json.JsonObject = helloOf()) {
        source.feed.value = queueFeed(*panes, hello = hello)
    }

    private fun TestScope.pause(millis: Long) {
        advanceTimeBy(millis)
        runCurrent()
    }

    private fun TestScope.tapChoice(p: Probe, index: Int) {
        p.vm.pick(p.card, p.card.choices.first { it.item.index == index }.item)
        runCurrent()
    }

    @Test
    fun theOldestWaitIsTheFirstCardAndTheCounterCounts() = runTest {
        val p = probe(
            paneJson("late", since = "2026-11-27T10:30:00Z", menu = menuJson("s1")),
            paneJson("old", since = "2026-11-27T09:00:00Z", menu = menuJson("s2")),
        )
        assertEquals("pane old", p.card.title)
        assertEquals(1, p.ui.position)
        assertEquals(2, p.ui.total)
        assertEquals(listOf(1, 2), p.card.choices.map { it.item.index })
    }

    @Test
    fun aMenuAnswerWaitsThreeSecondsUndoReturnsTheCardThenSends() = runTest {
        val p = probe(paneJson("a", since = "2026-11-27T09:00:00Z", menu = menuJson("s1")), paneJson("b", since = "2026-11-27T10:00:00Z", menu = menuJson("s2")))
        tapChoice(p, 1)
        assertEquals(QueuePhase.PendingUndo, p.card.phase)
        assertEquals("Yes", p.card.pickedLabel)
        p.vm.answerer.undo.answer(true)
        runCurrent()
        pause(5_000)
        assertTrue(p.source.fake.sent("ws.menu").isEmpty())
        assertEquals(QueuePhase.Ready, p.card.phase)
        assertEquals("pane a", p.card.title)

        tapChoice(p, 2)
        pause(2_000)
        assertTrue(p.source.fake.sent("ws.menu").isEmpty())
        pause(1_100)
        val call = p.source.fake.sent("ws.menu").single()!!
        assertEquals(buildJsonObject { put("paneKey", "a"); put("sig", "s1"); put("index", 2) }, call)
        assertEquals(QueuePhase.Sent, p.card.phase)
        pause(500)
        assertEquals("pane b", p.card.title)
        assertEquals(2, p.ui.position)
    }

    @Test
    fun aStaleAnswerFromTheDesktopTurnsTheCardStale() = runTest {
        val p = probe(paneJson("a", menu = menuJson("s1")))
        p.source.fake.fail("ws.menu", "stale")
        tapChoice(p, 1)
        pause(3_100)
        assertEquals(QueuePhase.Stale, p.card.phase)
        assertTrue(p.toasts.any { it is UiText.Res && it.id == R.string.push_menu_stale })
    }

    @Test
    fun aChangedMenuWhileOpenShowsStaleAndReloadShowsTheNewOne() = runTest {
        val p = probe(paneJson("a", menu = menuJson("s1")))
        p.emit(paneJson("a", menu = menuJson("s2", question = "Other?")))
        runCurrent()
        assertEquals(QueuePhase.Stale, p.card.phase)
        p.vm.reload(p.card)
        runCurrent()
        assertEquals(QueuePhase.Ready, p.card.phase)
        assertEquals("Other?", (p.card.question as dev.ccm.orrery.remote.feature.queue.domain.QueueQuestion.Plain).text)
    }

    @Test
    fun aPaneAnsweredOnTheDesktopShowsGoneAndLeavesInOneAndHalfSeconds() = runTest {
        val p = probe(paneJson("a", menu = menuJson("s1")), paneJson("b", menu = menuJson("s2")))
        p.emit(paneJson("a", rail = "working"), paneJson("b", menu = menuJson("s2")))
        runCurrent()
        assertEquals(QueuePhase.Gone, p.card.phase)
        pause(1_400)
        assertEquals("pane a", p.card.title)
        pause(200)
        assertEquals("pane b", p.card.title)
    }

    @Test
    fun skipMovesOnAndTheEndOffersToReviewSkippedCards() = runTest {
        val p = probe(paneJson("a", menu = menuJson("s1")), paneJson("b", menu = menuJson("s2")))
        p.vm.skip(p.card)
        runCurrent()
        assertEquals("pane b", p.card.title)
        assertTrue(p.source.fake.calls.isEmpty())
        p.vm.skip(p.card)
        runCurrent()
        assertNull(p.ui.current)
        assertEquals(2, p.ui.skipped)
        p.vm.reviewSkipped()
        assertEquals("pane a", p.card.title)
    }

    @Test
    fun snoozeSendsWsSnoozeShowsSnoozedThenMovesOnAfterFiveSeconds() = runTest {
        val p = probe(paneJson("a", menu = menuJson("s1")), paneJson("b", menu = menuJson("s2")))
        p.vm.snooze(p.card, 60)
        runCurrent()
        assertEquals(buildJsonObject { put("paneKey", "a"); put("minutes", 60) }, p.source.fake.sent("ws.snooze").single())
        assertEquals(QueuePhase.Snoozed, p.card.phase)
        assertEquals(60, p.card.snoozeMinutes)
        pause(4_000)
        assertEquals(QueuePhase.Snoozed, p.card.phase)
        pause(1_100)
        assertEquals("pane b", p.card.title)
    }

    @Test
    fun undoOfASnoozeSendsMinutesNullAndBringsTheCardBack() = runTest {
        val p = probe(paneJson("a", menu = menuJson("s1")))
        p.vm.snooze(p.card)
        runCurrent()
        p.emit(paneJson("a", menu = menuJson("s1"), snoozed = true))
        runCurrent()
        p.vm.undoSnooze(p.card)
        runCurrent()
        assertEquals(buildJsonObject { put("paneKey", "a"); put("minutes", JsonNull) }, p.source.fake.sent("ws.snooze").last())
        assertEquals(QueuePhase.Ready, p.card.phase)
        pause(6_000)
        assertEquals(QueuePhase.Ready, p.card.phase)
    }

    @Test
    fun undoAfterThePaneStoppedWaitingEndsAsGone() = runTest {
        val p = probe(paneJson("a", menu = menuJson("s1")))
        p.vm.snooze(p.card)
        runCurrent()
        p.emit(paneJson("a", rail = "working"))
        runCurrent()
        assertEquals(QueuePhase.Snoozed, p.card.phase)
        p.vm.undoSnooze(p.card)
        runCurrent()
        assertEquals(QueuePhase.Gone, p.card.phase)
    }

    @Test
    fun aSnoozedCardThatExpiresBringsThePaneBackToTheQueue() = runTest {
        val p = probe(paneJson("a", menu = menuJson("s1")))
        p.vm.snooze(p.card)
        runCurrent()
        p.emit(paneJson("a", menu = menuJson("s1"), snoozed = true))
        runCurrent()
        pause(6_000)
        assertNull(p.ui.current)
        p.emit(paneJson("a", menu = menuJson("s1")))
        runCurrent()
        assertEquals(QueuePhase.Ready, p.card.phase)
    }

    @Test
    fun aTextQuestionHasAReplyBoxThatSendsWsReply() = runTest {
        val p = probe(paneJson("a", question = "Which branch?"), paneJson("b", menu = menuJson("s2")))
        assertTrue(p.card.choices.isEmpty())
        p.vm.setDraft(p.card, "main")
        p.vm.send(p.card)
        runCurrent()
        assertEquals(buildJsonObject { put("paneKey", "a"); put("text", "main") }, p.source.fake.sent("ws.reply").single())
        assertEquals(QueuePhase.Sent, p.card.phase)
        pause(500)
        assertEquals("pane b", p.card.title)
    }

    @Test
    fun aDangerousReplyIsMarkedAuthedAfterConfirmAndNothingGoesOnCancel() = runTest {
        val p = probe(paneJson("a", question = "Run?"), hello = helloOf(danger = listOf("rm -rf")))
        p.vm.setDraft(p.card, "rm -rf /")
        p.vm.send(p.card)
        runCurrent()
        assertTrue(p.vm.danger.prompt.request.value != null)
        assertTrue(p.source.fake.calls.isEmpty())
        p.vm.danger.prompt.answer(false)
        runCurrent()
        assertTrue(p.source.fake.calls.isEmpty())
        assertEquals(QueuePhase.Ready, p.card.phase)
        p.vm.send(p.card)
        runCurrent()
        p.vm.danger.prompt.answer(true)
        runCurrent()
        assertEquals(
            buildJsonObject { put("paneKey", "a"); put("text", "rm -rf /"); put("authed", true) },
            p.source.fake.sent("ws.reply").single(),
        )
    }

    @Test
    fun tappingSendTwiceDuringTheDangerCheckSendsOnce() = runTest {
        val p = probe(paneJson("a", question = "Run?"), hello = helloOf(danger = listOf("rm -rf")))
        p.vm.setDraft(p.card, "rm -rf /")
        p.vm.send(p.card)
        p.vm.send(p.card)
        runCurrent()
        p.vm.danger.prompt.answer(true)
        runCurrent()
        pause(400)
        assertEquals(1, p.source.fake.sent("ws.reply").size)
    }

    @Test
    fun aReplyRefusedWithUseMenuTurnsStaleAndNotWaitingTurnsGone() = runTest {
        val p = probe(paneJson("a", question = "Name?"))
        p.source.fake.fail("ws.reply", "useMenu")
        p.vm.setDraft(p.card, "x")
        p.vm.send(p.card)
        runCurrent()
        assertEquals(QueuePhase.Stale, p.card.phase)
        val q = probe(paneJson("a", question = "Name?"))
        q.source.fake.fail("ws.reply", "notWaiting")
        q.vm.setDraft(q.card, "x")
        q.vm.send(q.card)
        runCurrent()
        assertEquals(QueuePhase.Gone, q.card.phase)
    }

    @Test
    fun aReplyThatTimesOutIsUnsureAndIsNotResentByItself() = runTest {
        val p = probe(paneJson("a", question = "Name?"))
        p.source.fake.fail("ws.reply", "timeout")
        p.vm.setDraft(p.card, "x")
        p.vm.send(p.card)
        runCurrent()
        pause(20_000)
        assertEquals(QueuePhase.Unsure, p.card.phase)
        assertEquals(1, p.source.fake.sent("ws.reply").size)
        p.emit(paneJson("a", rail = "working"))
        runCurrent()
        assertEquals(QueuePhase.Gone, p.card.phase)
        assertEquals(1, p.source.fake.sent("ws.reply").size)
    }

    @Test
    fun leavingTheQueueDropsAPendingMenuAnswer() = runTest {
        val p = probe(paneJson("a", menu = menuJson("s1")))
        tapChoice(p, 1)
        assertEquals(QueuePhase.PendingUndo, p.card.phase)
        p.vm.viewModelScope.cancel()
        pause(10_000)
        assertTrue(p.source.fake.sent("ws.menu").isEmpty())
    }

    @Test
    fun aQuestionThatChangesWhileTypingKeepsTheDraftAndGoesStale() = runTest {
        val p = probe(paneJson("a", question = "Name?"))
        p.vm.setDraft(p.card, "draft")
        p.emit(paneJson("a", question = "Which file?"))
        runCurrent()
        assertEquals(QueuePhase.Stale, p.card.phase)
        p.vm.reload(p.card)
        runCurrent()
        assertEquals("draft", p.card.draft)
    }

    @Test
    fun withoutTheQueueCapThereIsNoSnoozeAndMenuButtonsStillAnswer() = runTest {
        val p = probe(paneJson("a", menu = menuJson("s1")), hello = helloOf(cap = false))
        assertEquals(false, p.ui.cap)
        p.vm.snooze(p.card)
        runCurrent()
        assertTrue(p.source.fake.sent("ws.snooze").isEmpty())
        tapChoice(p, 1)
        pause(3_100)
        assertEquals(1, p.source.fake.sent("ws.menu").size)
    }

    @Test
    fun offlineBeforeTheFirstSyncIsNotAllDone() = runTest {
        val p = probe(FakeQueueSource(queueFeed(paneJson("a", menu = menuJson("s1")), link = QUEUE_OFFLINE, stale = true)))
        assertNull(p.ui.current)
        assertEquals(false, p.ui.synced)
        p.source.feed.value = queueFeed(paneJson("a", menu = menuJson("s1")), link = QUEUE_READY)
        runCurrent()
        assertEquals(true, p.ui.synced)
        assertEquals("pane a", p.card.title)
    }

    @Test
    fun losingTheConnectionMidCardKeepsItAndDisablesAnswers() = runTest {
        val p = probe(paneJson("a", menu = menuJson("s1")))
        p.source.feed.value = queueFeed(paneJson("a", rail = "idle"), link = QUEUE_OFFLINE, stale = true)
        runCurrent()
        assertEquals(false, p.ui.enabled)
        assertEquals(QueuePhase.Ready, p.card.phase)
        p.vm.pick(p.card, p.card.choices.first().item)
        p.vm.skip(p.card)
        runCurrent()
        pause(5_000)
        assertTrue(p.source.fake.calls.isEmpty())
        assertEquals(QueuePhase.Ready, p.card.phase)
    }

    @Test
    fun aViewRoleCannotAnswerAndGetsATapToast() = runTest {
        val p = probe(paneJson("a", menu = menuJson("s1")), hello = helloOf(role = "view"))
        tapChoice(p, 1)
        pause(5_000)
        assertTrue(p.source.fake.calls.isEmpty())
        assertEquals(QueuePhase.Ready, p.card.phase)
        assertTrue(p.toasts.any { it is UiText.Res && it.id == R.string.role_no_chat })
    }

    @Test
    fun stateChangesNeverSendAnythingOnTheirOwn() = runTest {
        val p = probe(paneJson("a", menu = menuJson("s1")), paneJson("b", question = "Name?"))
        repeat(6) { i ->
            p.emit(paneJson("a", menu = menuJson("s${i + 2}")), paneJson("b", question = "Q$i"))
            runCurrent()
            pause(1_000)
        }
        p.emit(paneJson("a", rail = "working"), paneJson("b", snoozed = true))
        runCurrent()
        pause(3_000)
        p.source.feed.value = queueFeed(paneJson("a", menu = menuJson("s9")), link = QUEUE_OFFLINE, stale = true)
        runCurrent()
        p.source.feed.value = queueFeed(paneJson("a", menu = menuJson("s9")), paneJson("c", menu = menuJson("z")))
        runCurrent()
        pause(30_000)
        assertTrue(p.source.fake.calls.isEmpty())
    }
}
