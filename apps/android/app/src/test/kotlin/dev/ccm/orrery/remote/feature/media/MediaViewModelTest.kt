package dev.ccm.orrery.remote.feature.media

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.media.ui.MediaViewModel
import kotlinx.coroutines.CompletableDeferred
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
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class MediaViewModelTest {
    @After
    fun tearDown() = Dispatchers.resetMain()

    private class Rig(val vm: MediaViewModel, val source: FakeMediaSource, val io: FakeImageIo, val toasts: MutableList<UiText>, val paths: MutableList<String>)

    private fun TestScope.rig(role: String = "full", cap: Boolean = true, io: FakeImageIo = FakeImageIo()): Rig {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val source = FakeMediaSource(role, cap)
        val vm = MediaViewModel("m", source, io, memPrefs())
        val toasts = mutableListOf<UiText>()
        val paths = mutableListOf<String>()
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { vm.runner.toasts.collect { toasts += it.text } }
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { vm.paths.collect { paths += it } }
        runCurrent()
        return Rig(vm, source, io, toasts, paths)
    }

    @Test
    fun uploadProgressesFromBusyToDoneAndHandsOverThePath() = runTest {
        val gate = CompletableDeferred<Unit>()
        val rig = rig(io = FakeImageIo().apply { this.gate = gate })
        assertTrue(rig.vm.ui.value.available)
        rig.vm.send("/w/api", "content://x/1")
        runCurrent()
        assertTrue(rig.vm.ui.value.busy)
        gate.complete(Unit)
        runCurrent()
        assertFalse(rig.vm.ui.value.busy)
        assertEquals(listOf("/w/api/.orrery/inbox/a.jpg"), rig.paths)
        assertTrue(UiText.Res(R.string.media_sent) in rig.toasts)
        assertEquals(listOf("content://x/1"), rig.io.discarded)
        assertEquals("/w/api", rig.vm.ui.value.offerRoot)
        assertEquals(JsonPrimitive("/w/api"), rig.source.fake.of("fs.put").single().second!!["root"])
    }

    @Test
    fun aCancelledPickerDoesNothing() = runTest {
        val rig = rig()
        rig.vm.send("/w/api", null)
        runCurrent()
        assertTrue(rig.source.fake.calls.isEmpty())
        assertFalse(rig.vm.ui.value.busy)
    }

    @Test
    fun anUploadErrorShowsAToastFreesTheButtonAndRetryWorks() = runTest {
        val rig = rig()
        rig.source.fake.failWith("offline")
        rig.vm.send("/w/api", "content://x/1")
        runCurrent()
        assertTrue(UiText.Res(R.string.media_err_offline) in rig.toasts)
        assertFalse(rig.vm.ui.value.busy)
        assertTrue(rig.paths.isEmpty())
        assertEquals(null, rig.vm.ui.value.offerRoot)
        rig.source.fake.responder = FakeMediaCommands().responder
        rig.vm.send("/w/api", "content://x/1")
        runCurrent()
        assertEquals(1, rig.paths.size)
    }

    @Test
    fun anUnreadablePhotoIsFailedAndDiscarded() = runTest {
        val rig = rig(io = FakeImageIo(readFails = true))
        rig.vm.send("/w/api", "content://x/2")
        runCurrent()
        assertTrue(UiText.Res(R.string.media_err_failed) in rig.toasts)
        assertEquals(listOf("content://x/2"), rig.io.discarded)
    }

    @Test
    fun aViewOnlyOrChatPhoneIsDeniedBeforeAnyCommand() = runTest {
        for (role in listOf("view", "chat")) {
            val rig = rig(role = role)
            assertFalse(rig.vm.ui.value.available)
            rig.vm.send("/w/api", "content://x/3")
            runCurrent()
            assertTrue(UiText.Res(R.string.role_need_full) in rig.toasts)
            assertTrue(rig.source.fake.calls.isEmpty())
            assertEquals(listOf("content://x/3"), rig.io.discarded)
        }
    }

    @Test
    fun aDesktopWithoutTheFsputCapIsNotAvailable() = runTest {
        assertFalse(rig(cap = false).vm.ui.value.available)
    }

    @Test
    fun theDesktopRoleDeniedDetailShowsTheRoleToast() = runTest {
        val rig = rig()
        rig.source.fake.failWith("denied", "role")
        rig.vm.send("/w/api", "content://x/4")
        runCurrent()
        assertTrue(UiText.Res(R.string.err_role_denied) in rig.toasts)
    }

    @Test
    fun theIgnoreOfferWritesTheGitignoreOnceOnAccept() = runTest {
        val rig = rig()
        rig.source.fake.responder = { type, fields ->
            when (type) {
                "fs.read" -> dev.ccm.orrery.remote.remote.command.CommandResult.Ok(
                    buildJsonObject {
                        put("data", buildJsonObject { put("kind", "missing") })
                    },
                )
                else -> FakeMediaCommands().responder(type, fields)
            }
        }
        rig.vm.send("/w/api", "content://x/5")
        runCurrent()
        rig.vm.acceptIgnore()
        runCurrent()
        assertEquals(null, rig.vm.ui.value.offerRoot)
        assertEquals(1, rig.source.fake.of("fs.write").size)
        assertTrue(UiText.Res(R.string.media_ignore_done) in rig.toasts)
        rig.vm.send("/w/api", "content://x/6")
        runCurrent()
        assertEquals(null, rig.vm.ui.value.offerRoot)
    }

    @Test
    fun decliningTheOfferRemembersTheRoot() = runTest {
        val rig = rig()
        rig.vm.send("/w/api", "content://x/7")
        runCurrent()
        rig.vm.declineIgnore()
        runCurrent()
        rig.vm.send("/w/api", "content://x/8")
        runCurrent()
        assertEquals(null, rig.vm.ui.value.offerRoot)
        assertTrue(rig.source.fake.of("fs.write").isEmpty())
    }
}
