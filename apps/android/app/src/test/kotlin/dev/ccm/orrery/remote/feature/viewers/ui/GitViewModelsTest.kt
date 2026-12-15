package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.viewers.FakeViewerSource
import dev.ccm.orrery.remote.feature.viewers.ROOT
import dev.ccm.orrery.remote.feature.viewers.cmdFail
import dev.ccm.orrery.remote.feature.viewers.confirmReply
import dev.ccm.orrery.remote.feature.viewers.entryJson
import dev.ccm.orrery.remote.feature.viewers.okReply
import dev.ccm.orrery.remote.feature.viewers.roleHello
import dev.ccm.orrery.remote.feature.viewers.statusJson
import dev.ccm.orrery.remote.feature.viewers.ui.changes.ChangesViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.git.BranchesViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.git.CommitViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.git.LogViewModel
import dev.ccm.orrery.remote.remote.command.ToastMessage
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

fun commitJson(hash: String, subject: String, vararg parents: String): JsonObject = buildJsonObject {
    put("hash", hash)
    put("parents", buildJsonArray { parents.forEach { add(JsonPrimitive(it)) } })
    put("author", "Ann")
    put("time", 1_700_000_000)
    put("refs", "")
    put("subject", subject)
}

fun logPageJson(more: Boolean, vararg commits: JsonObject): JsonObject = buildJsonObject {
    put("commits", JsonArray(commits.toList()))
    put("more", more)
}

fun refsJson(): JsonObject = buildJsonObject {
    put("head", buildJsonObject { put("branch", "main") })
    put(
        "local",
        buildJsonArray {
            add(buildJsonObject { put("ref", "refs/heads/main"); put("name", "main"); put("upstream", "origin/main"); put("ahead", 1); put("behind", 0) })
            add(buildJsonObject { put("ref", "refs/heads/feat"); put("name", "feat") })
        },
    )
    put("remotes", buildJsonArray { add(buildJsonObject { put("refs", buildJsonArray { add(buildJsonObject { put("ref", "refs/remotes/origin/main"); put("name", "origin/main") }) }) }) })
    put("tags", buildJsonArray { add(buildJsonObject { put("ref", "refs/tags/v1"); put("name", "v1") }) })
}

fun previewJson(exists: Boolean = true, hasUpstream: Boolean = true): JsonObject = buildJsonObject {
    put("local", "main")
    put("remote", "origin")
    put("branch", "main")
    put("exists", exists)
    put("hasUpstream", hasUpstream)
    put("commits", buildJsonArray { add(commitJson("c1", "one")) })
    put("more", false)
}

@OptIn(ExperimentalCoroutinesApi::class)
class GitViewModelsTest {
    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun TestScope.setup(role: String = "full"): FakeViewerSource {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val source = FakeViewerSource(backgroundScope)
        source.view.value = MachineView(hello = roleHello(role))
        source.commands.on("git.status") { okReply(statusJson(entryJson("a.kt", "M", "."), entryJson("b.kt", ".", "M"))) }
        return source
    }

    private fun TestScope.collect(flow: kotlinx.coroutines.flow.Flow<ToastMessage>): List<ToastMessage> {
        val out = mutableListOf<ToastMessage>()
        backgroundScope.launch { flow.toList(out) }
        runCurrent()
        return out
    }

    private fun JsonObject?.text(key: String) = (this!![key] as JsonPrimitive).content

    @Test
    fun stageAndUnstageSendPathsThenReload() = runTest {
        val source = setup()
        val vm = ChangesViewModel("m", ROOT, source)
        runCurrent()
        vm.stage(listOf("b.kt"))
        runCurrent()
        val staged = source.commands.fieldsOf("git.stage")!!["paths"] as JsonArray
        assertEquals(listOf("b.kt"), staged.map { (it as JsonPrimitive).content })
        vm.unstage(listOf("a.kt", "c.kt"))
        runCurrent()
        assertEquals(2, (source.commands.fieldsOf("git.unstage")!!["paths"] as JsonArray).size)
        assertEquals(3, source.commands.count("git.status"))
        vm.viewModelScope.cancel()
    }

    @Test
    fun chatRoleCannotStageAndGetsAToast() = runTest {
        val source = setup("chat")
        val vm = ChangesViewModel("m", ROOT, source)
        val toasts = collect(vm.toasts)
        runCurrent()
        vm.stage(listOf("b.kt"))
        vm.askDiscard(vm.state.value.data!!.unstaged.first())
        runCurrent()
        assertEquals(0, source.commands.count("git.stage"))
        assertNull(vm.pendingDiscard.value)
        assertEquals(listOf<UiText>(UiText.Res(R.string.role_need_full), UiText.Res(R.string.role_need_full)), toasts.map { it.text })
        vm.viewModelScope.cancel()
    }

    @Test
    fun discardWaitsForConfirmationAndCancelSendsNothing() = runTest {
        val source = setup()
        val vm = ChangesViewModel("m", ROOT, source)
        runCurrent()
        val entry = vm.state.value.data!!.unstaged.first()
        vm.askDiscard(entry)
        runCurrent()
        assertEquals(entry, vm.pendingDiscard.value)
        assertEquals(0, source.commands.count("git.discard"))
        vm.cancelDiscard()
        vm.confirmDiscard()
        runCurrent()
        assertEquals(0, source.commands.count("git.discard"))
        vm.askDiscard(entry)
        vm.confirmDiscard()
        runCurrent()
        assertEquals("b.kt", source.commands.fieldsOf("git.discard").text("path"))
        assertNull(vm.pendingDiscard.value)
        vm.viewModelScope.cancel()
    }

    @Test
    fun commitSendsTrimmedMessageClearsItAndReloads() = runTest {
        val source = setup()
        val vm = ChangesViewModel("m", ROOT, source)
        runCurrent()
        vm.setMessage("  fix bug  ")
        vm.commit()
        runCurrent()
        assertEquals("fix bug", source.commands.fieldsOf("git.commit").text("message"))
        assertEquals("", vm.commitUi.value.message)
        assertFalse(vm.commitUi.value.committing)
        assertEquals(2, source.commands.count("git.status"))
        vm.viewModelScope.cancel()
    }

    @Test
    fun commitDoesNothingWithoutMessageOrStagedFiles() = runTest {
        val source = setup()
        val vm = ChangesViewModel("m", ROOT, source)
        runCurrent()
        vm.commit()
        vm.setMessage("x")
        source.commands.on("git.status") { okReply(statusJson(entryJson("b.kt", ".", "M"))) }
        vm.reload()
        runCurrent()
        vm.commit()
        runCurrent()
        assertEquals(0, source.commands.count("git.commit"))
        vm.viewModelScope.cancel()
    }

    @Test
    fun failedCommitKeepsTheMessage() = runTest {
        val source = setup()
        source.commands.on("git.commit") { cmdFail("internal") }
        val vm = ChangesViewModel("m", ROOT, source)
        val toasts = collect(vm.toasts)
        runCurrent()
        vm.setMessage("fix")
        vm.commit()
        runCurrent()
        assertEquals("fix", vm.commitUi.value.message)
        assertFalse(vm.commitUi.value.committing)
        assertEquals(1, toasts.size)
        vm.viewModelScope.cancel()
    }

    @Test
    fun commitPendingConfirmKeepsMessageAndToasts() = runTest {
        val source = setup()
        source.commands.on("git.commit") { confirmReply() }
        val vm = ChangesViewModel("m", ROOT, source)
        val toasts = collect(vm.toasts)
        runCurrent()
        vm.setMessage("fix")
        vm.commit()
        runCurrent()
        assertEquals("fix", vm.commitUi.value.message)
        assertEquals(UiText.Res(R.string.v_wait_confirm), toasts.single().text)
        vm.viewModelScope.cancel()
    }

    @Test
    fun logPagesAppendWithSkipAndStopWhenNoMore() = runTest {
        val source = setup()
        var page = 0
        source.commands.on("log.page") {
            page++
            if (page == 1) okReply(logPageJson(true, commitJson("a1", "one"), commitJson("a2", "two", "p", "q"))) else okReply(logPageJson(false, commitJson("a3", "three")))
        }
        val vm = LogViewModel("m", ROOT, source)
        runCurrent()
        assertEquals(2, vm.ui.value.commits.size)
        assertTrue(vm.ui.value.more)
        assertTrue(vm.ui.value.commits[1].merge)
        vm.onVisible(1)
        runCurrent()
        val query = source.commands.fieldsOf("log.page")!!["query"] as JsonObject
        assertEquals("2", query.text("skip"))
        assertEquals(listOf("a1", "a2", "a3"), vm.ui.value.commits.map { it.hash })
        assertFalse(vm.ui.value.more)
        vm.loadMore()
        runCurrent()
        assertEquals(2, source.commands.count("log.page"))
        vm.viewModelScope.cancel()
    }

    @Test
    fun logDoesNotPreloadWhenFarFromTheEnd() = runTest {
        val source = setup()
        source.commands.on("log.page") { okReply(logPageJson(true, *Array(20) { commitJson("h$it", "c$it") })) }
        val vm = LogViewModel("m", ROOT, source)
        runCurrent()
        vm.onVisible(3)
        runCurrent()
        assertEquals(1, source.commands.count("log.page"))
        vm.onVisible(15)
        runCurrent()
        assertEquals(2, source.commands.count("log.page"))
        vm.viewModelScope.cancel()
    }

    @Test
    fun logReloadsFromTheTopOnGitChangedAfterDebounce() = runTest {
        val source = setup()
        source.commands.on("log.page") { okReply(logPageJson(false, commitJson("a1", "one"))) }
        val vm = LogViewModel("m", ROOT, source)
        runCurrent()
        assertEquals(1, source.commands.count("git.watch"))
        source.bus.emit(buildJsonObject { put("t", "git.changed"); put("root", ROOT) })
        runCurrent()
        advanceTimeBy(400)
        assertEquals(1, source.commands.count("log.page"))
        advanceTimeBy(200)
        runCurrent()
        assertEquals(2, source.commands.count("log.page"))
        vm.viewModelScope.cancel()
    }

    @Test
    fun logErrorKeepsLoadedCommitsAndRetryAppends() = runTest {
        val source = setup()
        var calls = 0
        source.commands.on("log.page") {
            calls++
            when (calls) {
                1 -> okReply(logPageJson(true, commitJson("a1", "one")))
                2 -> cmdFail("timeout")
                else -> okReply(logPageJson(false, commitJson("a2", "two")))
            }
        }
        val vm = LogViewModel("m", ROOT, source)
        runCurrent()
        vm.loadMore()
        runCurrent()
        assertNotNull(vm.ui.value.error)
        assertEquals(1, vm.ui.value.commits.size)
        vm.loadMore()
        runCurrent()
        assertNull(vm.ui.value.error)
        assertEquals(2, vm.ui.value.commits.size)
        vm.viewModelScope.cancel()
    }

    @Test
    fun commitDetailLoadsByHash() = runTest {
        val source = setup()
        source.commands.on("log.commit") { okReply(buildJsonObject { put("hash", "abc1234567"); put("message", "msg"); put("files", JsonArray(emptyList())) }) }
        val vm = CommitViewModel("m", ROOT, "abc1234567", source)
        runCurrent()
        assertEquals("abc1234567", source.commands.fieldsOf("log.commit").text("hash"))
        assertEquals("msg", vm.state.value.data!!.message)
        vm.viewModelScope.cancel()
    }

    @Test
    fun pushShowsPreviewFirstAndOnlyConfirmSendsIt() = runTest {
        val source = setup()
        source.commands.on("log.refs") { okReply(refsJson()) }
        source.commands.on("branch.push-preview") { okReply(previewJson(hasUpstream = false)) }
        val vm = BranchesViewModel("m", ROOT, source)
        runCurrent()
        val main = vm.state.value.data!!.local.first()
        vm.askPush(main)
        runCurrent()
        assertEquals("main", vm.dialog.value.push!!.preview.branch)
        assertEquals(0, source.commands.count("branch.push"))
        vm.cancelPush()
        runCurrent()
        assertEquals(0, source.commands.count("branch.push"))
        vm.askPush(main)
        runCurrent()
        vm.confirmPush()
        runCurrent()
        val sent = source.commands.fieldsOf("branch.push")
        assertEquals("refs/heads/main", sent.text("ref"))
        assertEquals("true", sent.text("setUpstream"))
        assertNull(vm.dialog.value.push)
        vm.viewModelScope.cancel()
    }

    @Test
    fun pushPreviewFailureToastsAndOpensNoDialog() = runTest {
        val source = setup()
        source.commands.on("log.refs") { okReply(refsJson()) }
        source.commands.on("branch.push-preview") { cmdFail("timeout") }
        val vm = BranchesViewModel("m", ROOT, source)
        val toasts = collect(vm.toasts)
        runCurrent()
        vm.askPush(vm.state.value.data!!.local.first())
        runCurrent()
        assertNull(vm.dialog.value.push)
        assertFalse(vm.dialog.value.previewing)
        assertEquals(1, toasts.size)
        vm.viewModelScope.cancel()
    }

    @Test
    fun deleteNeedsAConfirmedDialogAndViewRoleIsBlocked() = runTest {
        val source = setup()
        source.commands.on("log.refs") { okReply(refsJson()) }
        val vm = BranchesViewModel("m", ROOT, source)
        runCurrent()
        val feat = vm.state.value.data!!.local[1]
        vm.askDelete(feat)
        runCurrent()
        assertEquals(feat, vm.dialog.value.delete)
        assertEquals(0, source.commands.count("branch.delete"))
        vm.confirmDelete()
        runCurrent()
        assertEquals("refs/heads/feat", source.commands.fieldsOf("branch.delete").text("ref"))
        source.view.value = MachineView(hello = roleHello("view"))
        runCurrent()
        vm.askDelete(feat)
        vm.askCreate()
        vm.fetch()
        runCurrent()
        assertNull(vm.dialog.value.delete)
        assertFalse(vm.dialog.value.creating)
        assertEquals(0, source.commands.count("branch.fetch"))
        vm.viewModelScope.cancel()
    }

    @Test
    fun createUsesTrimmedNameWithCurrentHeadAsBase() = runTest {
        val source = setup()
        source.commands.on("log.refs") { okReply(refsJson()) }
        val vm = BranchesViewModel("m", ROOT, source)
        runCurrent()
        vm.askCreate()
        assertTrue(vm.dialog.value.creating)
        vm.create("  topic  ")
        runCurrent()
        val sent = source.commands.fieldsOf("branch.create")
        assertEquals("topic", sent.text("name"))
        assertEquals("main", sent.text("base"))
        assertEquals("false", sent.text("checkout"))
        assertFalse(vm.dialog.value.creating)
        vm.create("   ")
        runCurrent()
        assertEquals(1, source.commands.count("branch.create"))
        vm.viewModelScope.cancel()
    }

    @Test
    fun fetchAndUpdateReloadRefs() = runTest {
        val source = setup()
        source.commands.on("log.refs") { okReply(refsJson()) }
        val vm = BranchesViewModel("m", ROOT, source)
        runCurrent()
        vm.fetch()
        runCurrent()
        assertFalse(vm.dialog.value.fetching)
        vm.update(vm.state.value.data!!.local.first())
        runCurrent()
        assertEquals(1, source.commands.count("branch.fetch"))
        assertEquals(1, source.commands.count("branch.update"))
        assertEquals(3, source.commands.count("log.refs"))
        vm.viewModelScope.cancel()
    }
}
