package dev.ccm.orrery.remote.feature.deeplink

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.junit4.createComposeRule
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.deeplink.api.DeepLinkInbox
import dev.ccm.orrery.remote.feature.deeplink.api.LinkSurface
import dev.ccm.orrery.remote.feature.deeplink.engine.DeepLinkRunner
import dev.ccm.orrery.remote.feature.deeplink.ui.DeepLinkHost
import dev.ccm.orrery.remote.feature.home.api.HomeRoute
import dev.ccm.orrery.remote.feature.workspace.api.WorkspaceRoute
import androidx.navigation3.runtime.NavKey
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class DeepLinkHostTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun linkIsHeldWhileLockedAndOpensAfterUnlock() {
        val inbox = DeepLinkInbox({ 0L })
        val nav = FakeNav()
        val surface = LinkSurface()
        val runner = DeepLinkRunner(FakePort(), nav, surface)
        var shut by mutableStateOf(true)
        inbox.offerRaw("orrery-remote://m/m1")
        rule.setContent { OrreryTheme(darkTheme = true) { DeepLinkHost(inbox, surface, runner, shut) } }
        rule.waitForIdle()
        assertNotNull(inbox.pending.value)
        assertEquals(emptyList<NavKey>(), nav.stack)
        shut = false
        rule.waitForIdle()
        assertNull(inbox.pending.value)
        assertEquals(listOf<NavKey>(HomeRoute, WorkspaceRoute("m1")), nav.stack)
    }

    @Test
    fun linkNeverSendsPromptTextForPlainPane() {
        val inbox = DeepLinkInbox({ 0L })
        val port = FakePort()
        val surface = LinkSurface()
        val runner = DeepLinkRunner(port, FakeNav(), surface)
        inbox.offerRaw("orrery-remote://m/m1/p/p1")
        rule.setContent { OrreryTheme(darkTheme = true) { DeepLinkHost(inbox, surface, runner, false) } }
        rule.waitForIdle()
        assertEquals(0, port.commands.calls.size)
    }
}
