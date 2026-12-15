package dev.ccm.orrery.remote.feature.testdev

import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.testdev.domain.ACT_WAIT_MILLIS
import dev.ccm.orrery.remote.feature.testdev.domain.SHOT_WAIT_MILLIS
import dev.ccm.orrery.remote.feature.testdev.domain.TestAction
import dev.ccm.orrery.remote.feature.testdev.domain.TestDevReply
import dev.ccm.orrery.remote.feature.testdev.ui.TestDevViewModel
import dev.ccm.orrery.remote.feature.testdev.ui.testDevErrorText
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.cancel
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
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class TestDevViewModelTest {
    @After
    fun tearDown() = Dispatchers.resetMain()

    private class Rig(val vm: TestDevViewModel, val source: FakeTestDevSource, val auth: RecordingAuth, val toasts: MutableList<UiText>)

    private fun TestScope.rig(full: Boolean = true, role: String = "full", auth: RecordingAuth = RecordingAuth()): Rig {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val source = FakeTestDevSource()
        source.view.value = MachineView(hello = buildJsonObject { put("role", role) })
        source.on("qa.devices") { devicesReply(full = full) }
        val vm = TestDevViewModel("m", source, auth, now = { 1_000L })
        val toasts = mutableListOf<UiText>()
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { vm.toasts.collect { toasts += it.text } }
        runCurrent()
        return Rig(vm, source, auth, toasts)
    }

    @Test
    fun loadFillsTheViewAndPicksTheInstallableBuild() = runTest {
        val r = rig()
        val ui = r.vm.ui.value
        assertFalse(ui.loading)
        assertEquals(2, ui.view!!.devices.size)
        assertEquals("s1", ui.session)
        assertTrue(ui.full)
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun loadFailureKeepsAnErrorAndRetryRecovers() = runTest {
        val r = rig()
        r.source.on("qa.devices") { failure("offline") }
        r.vm.load()
        runCurrent()
        assertNotNull(r.vm.ui.value.error)
        assertNotNull(r.vm.ui.value.view)
        r.source.on("qa.devices") { devicesReply() }
        r.vm.load()
        runCurrent()
        assertNull(r.vm.ui.value.error)
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun roleEventsAndHelloReloadTheList() = runTest {
        val r = rig()
        assertEquals(1, r.source.count("qa.devices"))
        r.source.bus.emit(buildJsonObject { put("t", "device.role") })
        runCurrent()
        r.source.bus.emit(buildJsonObject { put("t", "hello") })
        r.source.bus.emit(buildJsonObject { put("t", "other") })
        runCurrent()
        assertEquals(3, r.source.count("qa.devices"))
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun shotUsesTheShotCommandKeepsTheImageInMemoryAndReplacesIt() = runTest {
        val r = rig()
        r.source.on("qa.shot") { shotReply() }
        val device = r.vm.ui.value.view!!.devices[0]
        r.vm.run(TestAction.Shot, device)
        runCurrent()
        val (type, fields, timeout) = r.source.last("qa.shot")
        assertEquals("qa.shot", type)
        assertEquals(SHOT_WAIT_MILLIS, timeout)
        assertEquals(setOf("device"), fields!!.keys)
        val first = r.vm.ui.value.shots.getValue("d1")
        assertEquals(1_000L, first.atMillis)
        r.vm.run(TestAction.Shot, device)
        runCurrent()
        assertEquals(1, r.vm.ui.value.shots.size)
        assertFalse(first === r.vm.ui.value.shots.getValue("d1"))
        assertTrue(r.vm.ui.value.busy.isEmpty())
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun anUnreadableShotToastsCaptureFailed() = runTest {
        val r = rig()
        r.source.on("qa.shot") { TestDevReply.Done(buildJsonObject { put("jpeg", "AAAA"); put("w", 1); put("h", 1) }) }
        r.vm.run(TestAction.Shot, r.vm.ui.value.view!!.devices[0])
        runCurrent()
        assertTrue(UiText.Res(R.string.qd_err_capture) in r.toasts)
        assertTrue(r.vm.ui.value.shots.isEmpty())
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun installAndLaunchUseActWithTheSelectedBuild() = runTest {
        val r = rig()
        val device = r.vm.ui.value.view!!.devices[0]
        r.vm.pickApp("s2")
        r.vm.run(TestAction.Launch, device)
        runCurrent()
        val (_, fields, timeout) = r.source.last("qa.act")
        assertEquals("launch", (fields!!["action"] as JsonPrimitive).content)
        assertEquals("s2", (fields["session"] as JsonPrimitive).content)
        assertEquals(ACT_WAIT_MILLIS, timeout)
        assertTrue(UiText.Res(R.string.qd_opened) in r.toasts)
        r.vm.run(TestAction.Install, device)
        runCurrent()
        assertEquals(1, r.source.count("qa.act"))
        r.vm.pickApp("s1")
        r.vm.run(TestAction.Install, device)
        runCurrent()
        assertEquals(2, r.source.count("qa.act"))
        assertTrue(UiText.Res(R.string.qd_done) in r.toasts)
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun wipeAndReinstallAskThePhoneFirstAndStopWhenRefused() = runTest {
        val r = rig(auth = RecordingAuth(allow = false))
        val device = r.vm.ui.value.view!!.devices[0]
        r.vm.run(TestAction.Clear, device)
        runCurrent()
        r.vm.run(TestAction.Reinstall, device)
        runCurrent()
        assertEquals(2, r.auth.asked)
        assertEquals(0, r.source.count("qa.act"))
        assertEquals(2, r.toasts.count { it == UiText.Res(R.string.qd_auth_failed) })
        r.auth.allow = true
        r.vm.run(TestAction.Clear, device)
        runCurrent()
        assertEquals(3, r.auth.asked)
        assertEquals(1, r.source.count("qa.act"))
        r.vm.run(TestAction.Launch, device)
        runCurrent()
        assertEquals(3, r.auth.asked)
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun desktopConfirmAndCancelAreReportedNotTreatedAsDone() = runTest {
        val r = rig()
        val device = r.vm.ui.value.view!!.devices[0]
        r.source.on("qa.act") { TestDevReply.Pending }
        r.vm.run(TestAction.Clear, device)
        runCurrent()
        assertTrue(UiText.Res(R.string.v_wait_confirm) in r.toasts)
        r.source.on("qa.act") { TestDevReply.Cancelled }
        r.vm.run(TestAction.Clear, device)
        runCurrent()
        assertTrue(UiText.Res(R.string.v_cancelled) in r.toasts)
        assertFalse(UiText.Res(R.string.qd_done) in r.toasts)
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun failuresMapToTheirOwnMessages() = runTest {
        val r = rig()
        val device = r.vm.ui.value.view!!.devices[0]
        r.source.on("qa.act") { failure("signature") }
        r.vm.run(TestAction.Install, device)
        runCurrent()
        assertTrue(UiText.Res(R.string.qd_err_signature) in r.toasts)
        r.source.on("qa.act") { failure("weird") }
        r.vm.run(TestAction.Install, device)
        runCurrent()
        assertTrue(UiText.Res(R.string.qd_err_action, listOf("weird")) in r.toasts)
        assertTrue(r.vm.ui.value.busy.isEmpty())
        assertEquals(UiText.Res(R.string.qd_err_unauthorized), testDevErrorText(dev.ccm.orrery.remote.feature.testdev.domain.TestDevFailure("unauthorized")))
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun viewRoleOrDesktopWithoutFullCannotRunAnything() = runTest {
        val a = rig(role = "view")
        a.vm.run(TestAction.Shot, a.vm.ui.value.view!!.devices[0])
        runCurrent()
        assertEquals(0, a.source.count("qa.shot"))
        assertFalse(a.vm.ui.value.full)
        a.vm.viewModelScope.cancel()
        val b = rig(full = false)
        b.vm.run(TestAction.Shot, b.vm.ui.value.view!!.devices[0])
        runCurrent()
        assertEquals(0, b.source.count("qa.shot"))
        b.vm.viewModelScope.cancel()
    }

    @Test
    fun anOfflineDeviceAndABusyDeviceIgnoreTaps() = runTest {
        val r = rig()
        r.source.on("qa.shot") { shotReply() }
        r.vm.run(TestAction.Shot, r.vm.ui.value.view!!.devices[1])
        runCurrent()
        assertEquals(0, r.source.count("qa.shot"))
        val ready = r.vm.ui.value.view!!.devices[0]
        r.vm.run(TestAction.Shot, ready)
        r.vm.run(TestAction.Shot, ready)
        runCurrent()
        assertEquals(1, r.source.count("qa.shot"))
        r.vm.viewModelScope.cancel()
    }
}
