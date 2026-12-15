package dev.ccm.orrery.remote.feature.clip

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.clip.domain.ClipPushResult
import dev.ccm.orrery.remote.feature.clip.domain.MAX_CLIP_BYTES
import dev.ccm.orrery.remote.feature.clip.domain.clipEventText
import dev.ccm.orrery.remote.feature.clip.domain.pushClip
import dev.ccm.orrery.remote.feature.clip.ui.ClipListener
import dev.ccm.orrery.remote.feature.clip.ui.ClipTile
import dev.ccm.orrery.remote.feature.clip.ui.ClipViewModel
import dev.ccm.orrery.remote.remote.command.CommandError
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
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
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class ClipTest {
    @get:Rule
    val rule = createComposeRule()

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun event(type: String, text: Any?) = buildJsonObject {
        put("t", type)
        if (text is String) put("text", text)
        if (text is Int) put("text", text)
    }

    @Test
    fun clipEventTextAcceptsPlainClipEventsOnly() {
        assertEquals("hello", clipEventText(event("clip", "hello")))
        assertNull(clipEventText(event("clip", "")))
        assertNull(clipEventText(event("clip", 5)))
        assertNull(clipEventText(event("clip", null)))
        assertNull(clipEventText(event("ws.patch", "x")))
        assertNull(clipEventText(event("clip", "a".repeat(MAX_CLIP_BYTES + 1))))
        assertNotNull(clipEventText(event("clip", "a".repeat(MAX_CLIP_BYTES))))
    }

    @Test
    fun pushSendsTheTextAndReportsSent() = runTest {
        val commands = FakeClipCommands()
        assertEquals(ClipPushResult.Sent, pushClip(commands, "copied"))
        assertEquals("clip.push", commands.calls.single().first)
        assertEquals(JsonPrimitive("copied"), commands.calls.single().second!!["text"])
    }

    @Test
    fun neverCallsTheComputerForAnEmptyOrOversizedClipboard() = runTest {
        val commands = FakeClipCommands()
        assertEquals(ClipPushResult.Empty, pushClip(commands, null))
        assertEquals(ClipPushResult.Empty, pushClip(commands, ""))
        assertEquals(ClipPushResult.TooLarge, pushClip(commands, "é".repeat(MAX_CLIP_BYTES)))
        assertTrue(commands.calls.isEmpty())
    }

    @Test
    fun mapsTheComputerErrors() = runTest {
        suspend fun fail(code: String, detail: String? = null): ClipPushResult {
            val commands = FakeClipCommands().apply { error = CommandError(code, detail, null) }
            return pushClip(commands, "x")
        }
        assertEquals(ClipPushResult.Secret, fail("secret"))
        assertEquals(ClipPushResult.TooLarge, fail("limit"))
        assertEquals(ClipPushResult.Denied, fail("denied"))
        assertEquals(ClipPushResult.Offline, fail("offline"))
        assertEquals(ClipPushResult.Offline, fail("timeout"))
        assertEquals(ClipPushResult.Failed, fail("internal"))
        assertEquals(ClipPushResult.Role, fail("denied", "role"))
    }

    private class Rig(val vm: ClipViewModel, val source: FakeClipSource, val clipboard: FakeClipboard, val toasts: MutableList<UiText>)

    private fun TestScope.rig(role: String = "full", cap: Boolean = true, clip: String? = "from phone"): Rig {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val source = FakeClipSource(role, cap)
        val clipboard = FakeClipboard(clip)
        val vm = ClipViewModel("m", source, clipboard)
        val toasts = mutableListOf<UiText>()
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { vm.runner.toasts.collect { toasts += it.text } }
        runCurrent()
        return Rig(vm, source, clipboard, toasts)
    }

    @Test
    fun sendReadsThePhoneClipboardAndShowsSent() = runTest {
        val rig = rig()
        rig.vm.send()
        runCurrent()
        assertEquals(JsonPrimitive("from phone"), rig.source.fake.calls.single().second!!["text"])
        assertEquals(listOf<UiText>(UiText.Res(R.string.clip_sent)), rig.toasts)
    }

    @Test
    fun anEmptyClipboardSendsNothing() = runTest {
        val rig = rig(clip = null)
        rig.vm.send()
        runCurrent()
        assertTrue(rig.source.fake.calls.isEmpty())
        assertEquals(listOf<UiText>(UiText.Res(R.string.clip_empty)), rig.toasts)
    }

    @Test
    fun roleDeniedStopsBeforeReadingOrSending() = runTest {
        val rig = rig(role = "chat")
        rig.vm.send()
        runCurrent()
        assertTrue(rig.source.fake.calls.isEmpty())
        assertEquals(listOf<UiText>(UiText.Res(R.string.role_need_full)), rig.toasts)
    }

    @Test
    fun aClipEventIsCopiedToThePhoneOthersAreIgnored() = runTest {
        val rig = rig()
        val job = backgroundScope.launch(StandardTestDispatcher(testScheduler)) { rig.vm.listen() }
        runCurrent()
        rig.source.bus.tryEmit(event("ws.patch", null))
        rig.source.bus.tryEmit(event("clip", ""))
        rig.source.bus.tryEmit(event("clip", "from desktop"))
        runCurrent()
        assertEquals(listOf("from desktop"), rig.clipboard.written)
        assertEquals(listOf<UiText>(UiText.Res(R.string.clip_received)), rig.toasts)
        job.cancel()
        rig.source.bus.tryEmit(event("clip", "late"))
        runCurrent()
        assertEquals(listOf("from desktop"), rig.clipboard.written)
    }

    @Test
    fun aClipboardThatRefusesTheWriteShowsNoToast() = runTest {
        val rig = rig()
        rig.clipboard.writeFails = true
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { rig.vm.listen() }
        runCurrent()
        rig.source.bus.tryEmit(event("clip", "x"))
        runCurrent()
        assertTrue(rig.toasts.isEmpty())
    }

    @Test
    fun theTileIsHiddenWithoutTheClipCap() {
        val vm = ClipViewModel("m", FakeClipSource(cap = false), FakeClipboard())
        rule.setContent { OrreryTheme(darkTheme = false) { ClipTile(vm, {}) } }
        rule.waitForIdle()
        assertEquals(0, rule.onAllNodes(hasTestTag("clip-send")).fetchSemanticsNodes().size)
    }

    @Test
    fun tappingTheTileSendsAndToasts() {
        val source = FakeClipSource()
        val toasts = mutableListOf<UiText>()
        val vm = ClipViewModel("m", source, FakeClipboard("from phone"))
        rule.setContent { OrreryTheme(darkTheme = false) { ClipTile(vm, { toasts += it }) } }
        rule.waitForIdle()
        rule.onNodeWithTag("clip-send").assertIsDisplayed().performClick()
        rule.waitUntil(5000) { toasts.isNotEmpty() }
        assertEquals("clip.push", source.fake.calls.single().first)
        assertEquals(UiText.Res(R.string.clip_sent), toasts.single())
    }

    @Test
    fun theListenerCopiesAndToastsThenStopsWhenRemoved() {
        val source = FakeClipSource()
        val clipboard = FakeClipboard()
        val toasts = mutableListOf<UiText>()
        val vm = ClipViewModel("m", source, clipboard)
        var shown by mutableStateOf(true)
        rule.setContent { if (shown) ClipListener(vm) { toasts += it } }
        rule.waitForIdle()
        source.bus.tryEmit(event("clip", "from desktop"))
        rule.waitUntil(5000) { toasts.isNotEmpty() }
        assertEquals(listOf("from desktop"), clipboard.written)
        shown = false
        rule.waitForIdle()
        source.bus.tryEmit(event("clip", "late"))
        rule.waitForIdle()
        assertEquals(listOf("from desktop"), clipboard.written)
    }
}
