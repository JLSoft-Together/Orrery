package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.draft.ChatDrafts
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import dev.ccm.orrery.remote.feature.viewers.FakeViewerSource
import dev.ccm.orrery.remote.feature.viewers.ROOT
import dev.ccm.orrery.remote.feature.viewers.data.ReviewBoard
import dev.ccm.orrery.remote.feature.viewers.domain.diff.LineRef
import dev.ccm.orrery.remote.feature.viewers.domain.diff.ReviewComment
import dev.ccm.orrery.remote.feature.viewers.domain.diff.reviewKey
import dev.ccm.orrery.remote.feature.viewers.entryJson
import dev.ccm.orrery.remote.feature.viewers.okReply
import dev.ccm.orrery.remote.feature.viewers.statusJson
import dev.ccm.orrery.remote.feature.viewers.ui.changes.ChangesViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.changes.diffOrder
import dev.ccm.orrery.remote.feature.viewers.ui.diff.DiffPanelViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.diff.ReviewViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.diff.gitDiffRequest
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class ChangesReviewViewModelTest {
    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun TestScope.setup(): FakeViewerSource {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        return FakeViewerSource(backgroundScope)
    }

    private fun gitChanged() = buildJsonObject {
        put("t", "git.changed")
        put("root", ROOT)
    }

    @Test
    fun changesLoadWatchAndReloadOnGitEvents() = runTest {
        val source = setup()
        source.commands.on("git.status") { okReply(statusJson(entryJson("lib/a.kt", ".", "M"), entryJson("b.kt", "M", "M"))) }
        val vm = ChangesViewModel("m", ROOT, source)
        runCurrent()
        val status = vm.state.value.data!!
        assertEquals(2, status.entries.size)
        assertEquals(1, source.commands.count("git.watch"))
        assertEquals(1, source.commands.count("git.status"))
        source.bus.emit(gitChanged())
        advanceTimeBy(400)
        runCurrent()
        assertEquals(2, source.commands.count("git.status"))
        vm.viewModelScope.cancel()
    }

    @Test
    fun diffOrderListsEachFileOnceStagedFirst() = runTest {
        val source = setup()
        source.commands.on("git.status") { okReply(statusJson(entryJson("a.kt", ".", "M"), entryJson("b.kt", "M", "M"), entryJson("c.kt", "A", ".", "added"))) }
        val vm = ChangesViewModel("m", ROOT, source)
        runCurrent()
        assertEquals(listOf("b.kt", "c.kt", "a.kt"), diffOrder(vm.state.value.data!!).map { it.path })
        vm.viewModelScope.cancel()
    }

    @Test
    fun diffPanelAsksGitDiffAndReloadsOnChange() = runTest {
        val source = setup()
        source.commands.on("git.diff") { okReply(buildJsonObject { put("text", "@@ -1 +1 @@\n-a\n+b\n") }) }
        val request = gitDiffRequest(ROOT, "lib/a.kt")
        val vm = DiffPanelViewModel("m", request, source, work = StandardTestDispatcher(testScheduler))
        runCurrent()
        assertTrue(request.reviewable)
        assertEquals(JsonPrimitive("lib/a.kt"), source.commands.fieldsOf("git.diff")!!["path"])
        assertTrue(vm.state.value.has)
        source.bus.emit(gitChanged())
        advanceTimeBy(400)
        runCurrent()
        assertEquals(2, source.commands.count("git.diff"))
        vm.viewModelScope.cancel()
    }

    private class Review(val vm: ReviewViewModel, val source: FakeViewerSource, val drafts: ChatDrafts, val toasts: MutableList<UiText>)

    private fun tabsOf(vararg keys: String): JsonArray = buildJsonArray {
        add(
            buildJsonObject {
                put("key", "t1")
                put(
                    "panes",
                    buildJsonArray {
                        for (key in keys) {
                            add(
                                buildJsonObject {
                                    put("key", key)
                                    put("kind", "term")
                                    put("agent", "claude")
                                    put("cwd", ROOT)
                                },
                            )
                        }
                    },
                )
            },
        )
    }

    private fun TestScope.review(role: String = "full", chat: Boolean = true, panes: List<String> = listOf("p1")): Review {
        val source = setup()
        source.view.value = MachineView(
            hello = buildJsonObject {
                put("role", role)
                if (chat) put("chat", 1)
            },
            workspace = buildJsonObject { put("tabs", tabsOf(*panes.toTypedArray())) },
        )
        val drafts = ChatDrafts()
        val board = ReviewBoard(reviewKey("m", ROOT), MemorySecureKv(), backgroundScope)
        val vm = ReviewViewModel("m", ROOT, source, board, drafts) { it.toString() }
        val toasts = mutableListOf<UiText>()
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { vm.toasts.collect { toasts += it.text } }
        runCurrent()
        vm.put(ReviewComment("lib/a.kt", false, 3, "val x", "rename"))
        runCurrent()
        return Review(vm, source, drafts, toasts)
    }

    @Test
    fun viewRoleCannotSendAReview() = runTest {
        val r = review(role = "view")
        r.vm.send()
        runCurrent()
        assertTrue(r.toasts.isNotEmpty())
        assertNull(r.drafts.peek("m", "p1"))
        assertEquals(1, r.vm.draft.value.count)
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun oneAgentGetsTheDraftAndTheCommentsAreCleared() = runTest {
        val r = review()
        var opened: String? = null
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { r.vm.opens.collect { opened = it } }
        runCurrent()
        r.vm.send()
        runCurrent()
        assertTrue(r.drafts.peek("m", "p1")!!.contains("lib/a.kt:3"))
        assertEquals("p1", opened)
        assertEquals(0, r.vm.draft.value.count)
        assertTrue(UiText.Res(R.string.review_not_sent) in r.toasts)
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun severalAgentsAskWhichOne() = runTest {
        val r = review(panes = listOf("p1", "p2"))
        r.vm.send()
        runCurrent()
        assertEquals(listOf("p1", "p2"), r.vm.pick.value!!.map { it.key })
        r.vm.pickPane("p2")
        runCurrent()
        assertTrue(r.drafts.peek("m", "p2") != null)
        assertNull(r.vm.pick.value)
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun anAgentWithoutChatIsToldToOpenItsChatFirst() = runTest {
        val r = review(chat = false)
        r.vm.send()
        runCurrent()
        assertTrue(UiText.Res(R.string.review_no_chat) in r.toasts)
        assertNull(r.drafts.peek("m", "p1"))
        assertEquals(1, r.vm.draft.value.count)
        r.vm.remove("lib/a.kt", LineRef(false, 3))
        runCurrent()
        assertEquals(0, r.vm.draft.value.count)
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun noAgentPaneGivesATimedToast() = runTest {
        val r = review(panes = emptyList())
        r.vm.send()
        runCurrent()
        assertTrue(UiText.Res(R.string.run_log_no_agent) in r.toasts)
        r.vm.viewModelScope.cancel()
    }
}

