package dev.ccm.orrery.remote.feature.inbox

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.inbox.api.InboxTarget
import dev.ccm.orrery.remote.feature.inbox.data.InboxFeed
import dev.ccm.orrery.remote.feature.inbox.data.InboxSource
import dev.ccm.orrery.remote.feature.inbox.domain.MachineInbox
import dev.ccm.orrery.remote.feature.inbox.domain.parseInboxWorkspace
import dev.ccm.orrery.remote.feature.inbox.ui.AllInboxScreen
import dev.ccm.orrery.remote.feature.inbox.ui.AllInboxViewModel
import dev.ccm.orrery.remote.feature.inbox.ui.InboxScreen
import dev.ccm.orrery.remote.feature.inbox.ui.InboxViewModel
import dev.ccm.orrery.remote.feature.queue.menuJson
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flowOf
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private val ready = LinkState(LinkStatus.Ready, LinkRoute.Lan)

private class FakeInbox(private val workspaces: Map<String, JsonObject?>) : InboxSource {
    val calls = mutableListOf<String>()

    override fun machine(machineId: String): Flow<InboxFeed> =
        flowOf(InboxFeed("Mac", ready, MachineView(workspace = workspaces[machineId], stale = false)))

    override fun all(): Flow<List<MachineInbox>> =
        flowOf(workspaces.map { (id, ws) -> MachineInbox(id, if (id == "a") "Mac" else "Windows PC", parseInboxWorkspace(ws), live = id == "a") })

    override fun commands(machineId: String): MachineCommands = object : MachineCommands {
        override val link: LinkState = ready

        override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult {
            calls += "$machineId:$type"
            return CommandResult.Ok(buildJsonObject { })
        }
    }

    override suspend fun enterAll(): Set<String> = emptySet()

    override suspend fun leave(added: Set<String>) = Unit
}

private val busy = inboxWorkspace(
    inboxPane("p1", rail = "asked", menu = menuJson("s1", "Delete build folder?")),
    inboxPane("p2", rail = "failed"),
    inboxPane("p3", rail = "done"),
)

abstract class InboxShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    private fun inboxVm(ws: JsonObject?) = InboxViewModel("a", FakeInbox(mapOf("a" to ws)))

    private fun waitFor(tag: String) = rule.waitUntil(10_000) {
        rule.mainClock.advanceTimeByFrame()
        rule.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty()
    }

    protected fun shootInbox(dark: Boolean, ws: JsonObject?, name: String) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            OrreryTheme(darkTheme = dark) {
                InboxScreen("a", inboxVm(ws), { 0L }, {}, {}, Modifier.fillMaxSize().background(Orrery.colors.canvas))
            }
        }
        waitFor("inbox-$name")
        rule.mainClock.advanceTimeBy(400)
        rule.onRoot().captureRoboImage("src/test/screenshots/inbox_${name}_${if (dark) "dark" else "light"}_$suffix.png")
    }

    protected fun shootAll(dark: Boolean, name: String) {
        val source = FakeInbox(mapOf("a" to busy, "b" to inboxWorkspace(inboxPane("p9", rail = "asked", menu = menuJson("s9", "Run the migration?")))))
        rule.mainClock.autoAdvance = false
        rule.setContent {
            OrreryTheme(darkTheme = dark) {
                AllInboxScreen(AllInboxViewModel(source, CoroutineScope(Dispatchers.Unconfined)), { 0L }, {}, {}, Modifier.fillMaxSize().background(Orrery.colors.canvas))
            }
        }
        waitFor("all-$name")
        rule.mainClock.advanceTimeBy(400)
        rule.onRoot().captureRoboImage("src/test/screenshots/all_inbox_${name}_${if (dark) "dark" else "light"}_$suffix.png")
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class InboxShotsEnTest : InboxShots("en") {
    @Test fun listDark() = shootInbox(true, busy, "list")

    @Test fun emptyLight() = shootInbox(false, inboxWorkspace(), "empty")

    @Test fun allDark() = shootAll(true, "list")
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h640dp-xxhdpi")
class InboxShotsViTest : InboxShots("vi") {
    @Test fun listLight() = shootInbox(false, busy, "list")

    @Test fun allLight() = shootAll(false, "list")
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class InboxBehaviourTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun tapRowOpensTargetWithChatOffAndTerminalRoute() {
        var opened: InboxTarget? = null
        val vm = InboxViewModel("a", FakeInbox(mapOf("a" to busy)))
        rule.setContent { OrreryTheme(darkTheme = true) { InboxScreen("a", vm, { 0L }, { opened = it }, {}) } }
        rule.waitForIdle()
        rule.waitUntil(5_000) { rule.onAllNodesWithTag("inbox-p2").fetchSemanticsNodes().isNotEmpty() }
        rule.onNodeWithTag("inbox-p2").performClick()
        assertEquals(InboxTarget("a", "p2", null, false), opened)
    }

    @Test
    fun pickingInlineChoiceSendsOnlyAfterUndoWindowAndHidesRow() {
        val source = FakeInbox(mapOf("a" to busy))
        val vm = AllInboxViewModel(source, CoroutineScope(Dispatchers.Unconfined), undoMillis = 100)
        rule.setContent { OrreryTheme(darkTheme = true) { AllInboxScreen(vm, { 0L }, {}, {}) } }
        rule.waitForIdle()
        rule.waitUntil(5_000) { rule.onAllNodesWithTag("all-pick-1").fetchSemanticsNodes().isNotEmpty() }
        rule.onNodeWithTag("all-pick-1").performClick()
        assertEquals(emptyList<String>(), source.calls)
        org.robolectric.shadows.ShadowLooper.idleMainLooper(400, java.util.concurrent.TimeUnit.MILLISECONDS)
        rule.waitUntil(5_000) { source.calls.isNotEmpty() }
        assertEquals(listOf("a:ws.menu"), source.calls)
        rule.waitUntil(5_000) { rule.onAllNodesWithTag("all-pick-1").fetchSemanticsNodes().isEmpty() }
    }
}
