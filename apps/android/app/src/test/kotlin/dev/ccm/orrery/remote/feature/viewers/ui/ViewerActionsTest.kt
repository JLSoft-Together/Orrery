package dev.ccm.orrery.remote.feature.viewers.ui

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.viewers.FakeViewerSource
import dev.ccm.orrery.remote.feature.viewers.ROOT
import dev.ccm.orrery.remote.feature.viewers.cancelledReply
import dev.ccm.orrery.remote.feature.viewers.confirmReply
import dev.ccm.orrery.remote.feature.viewers.dataFail
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerReply
import dev.ccm.orrery.remote.remote.command.RoleNeed
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class ViewerActionsTest {
    private val toasts = mutableListOf<UiText>()
    private val confirms = MutableStateFlow(0)
    private var role = DeviceRole.Full

    private fun TestScope.actions(source: FakeViewerSource) =
        ViewerActions(source.api("m"), confirms, backgroundScope, { toasts += it }, { role })

    @Test
    fun doneRunsSuccessAndAfter() = runTest {
        val source = FakeViewerSource(backgroundScope)
        var after = 0
        val reply = actions(source).run("git.stage", success = UiText.Res(R.string.v_saved), after = { after++ })
        assertTrue(reply is ViewerReply.Done)
        assertEquals(listOf<UiText>(UiText.Res(R.string.v_saved)), toasts)
        assertEquals(1, after)
    }

    @Test
    fun pendingToastsThenReloadsOnceConfirmsDrain() = runTest {
        val source = FakeViewerSource(backgroundScope)
        source.commands.on("git.discard") { confirmReply() }
        var after = 0
        val actions = actions(source)
        assertEquals(ViewerReply.Pending, actions.run("git.discard", after = { after++ }))
        runCurrent()
        assertEquals(listOf<UiText>(UiText.Res(R.string.v_wait_confirm)), toasts)
        confirms.value = 1
        runCurrent()
        advanceTimeBy(2_000)
        assertEquals(0, after)
        confirms.value = 0
        runCurrent()
        advanceTimeBy(799)
        assertEquals(0, after)
        advanceTimeBy(2)
        runCurrent()
        assertEquals(1, after)
    }

    @Test
    fun cancelledToastsAndSkipsAfter() = runTest {
        val source = FakeViewerSource(backgroundScope)
        source.commands.on("git.discard") { cancelledReply() }
        var after = 0
        assertEquals(ViewerReply.Cancelled, actions(source).run("git.discard", after = { after++ }))
        assertEquals(listOf<UiText>(UiText.Res(R.string.v_cancelled)), toasts)
        assertEquals(0, after)
    }

    @Test
    fun failureToastsMappedErrorAndReturnsNull() = runTest {
        val source = FakeViewerSource(backgroundScope)
        source.commands.on("git.commit") { dataFail("empty-message") }
        assertNull(actions(source).run("git.commit"))
        assertEquals(listOf<UiText>(UiText.Res(R.string.v_err_empty_message)), toasts)
    }

    @Test
    fun writeActionsAreGatedByRole() = runTest {
        val source = FakeViewerSource(backgroundScope)
        role = DeviceRole.Chat
        assertNull(actions(source).run("git.commit", need = RoleNeed.Full))
        assertEquals(listOf<UiText>(UiText.Res(R.string.role_need_full)), toasts)
        assertEquals(0, source.commands.calls.size)
        role = DeviceRole.Full
        assertTrue(actions(source).run("git.commit", need = RoleNeed.Full) is ViewerReply.Done)
    }

    @Test
    fun rootConstantIsUsedByFixtures() {
        assertTrue(ROOT.startsWith("C:"))
    }
}
