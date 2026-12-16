package dev.ccm.orrery.remote.feature.terminal.ui

import dev.ccm.orrery.remote.feature.terminal.domain.PaneContext
import dev.ccm.orrery.remote.remote.role.DeviceRole
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class InputHintTest {
    private fun state(role: DeviceRole, attached: Boolean = true) = TerminalUiState(PaneContext(pane(), role = role), attached = attached)

    @Test
    fun fullRoleOnlineIsReady() {
        assertEquals(InputHint.Ready, state(DeviceRole.Full).inputHint)
    }

    @Test
    fun chatRoleOnlineSaysNeedFullNotOffline() {
        val s = state(DeviceRole.Chat)
        assertFalse(s.inputEnabled)
        assertEquals(InputHint.NeedFull, s.inputHint)
    }

    @Test
    fun viewRoleSaysViewOnly() {
        assertEquals(InputHint.ViewOnly, state(DeviceRole.View).inputHint)
    }

    @Test
    fun fullRoleNotAttachedIsOffline() {
        assertEquals(InputHint.Offline, state(DeviceRole.Full, attached = false).inputHint)
    }
}
