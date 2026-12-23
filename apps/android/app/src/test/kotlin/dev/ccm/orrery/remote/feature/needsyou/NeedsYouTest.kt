package dev.ccm.orrery.remote.feature.needsyou

import android.app.NotificationManager
import android.content.Context
import android.os.Looper
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.test.core.app.ApplicationProvider
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.inbox.api.InboxEntry
import dev.ccm.orrery.remote.feature.inbox.api.InboxTarget
import dev.ccm.orrery.remote.feature.inbox.api.MachineLive
import dev.ccm.orrery.remote.feature.inbox.api.NeedsChoice
import dev.ccm.orrery.remote.feature.inbox.api.NeedsItem
import dev.ccm.orrery.remote.feature.needsyou.data.LauncherBadge
import dev.ccm.orrery.remote.feature.needsyou.data.NeedsSource
import dev.ccm.orrery.remote.feature.needsyou.domain.NeedsRow
import dev.ccm.orrery.remote.feature.needsyou.domain.PushedCount
import dev.ccm.orrery.remote.feature.needsyou.domain.buildNeeds
import dev.ccm.orrery.remote.feature.needsyou.domain.liveNeedsCount
import dev.ccm.orrery.remote.feature.needsyou.ui.NeedsActions
import dev.ccm.orrery.remote.feature.needsyou.ui.NeedsYouScreen
import dev.ccm.orrery.remote.feature.needsyou.ui.NeedsYouViewModel
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.map
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

fun need(
    key: String,
    machine: String = "a",
    since: Long? = null,
    live: Boolean = true,
    reason: String = "question",
    choices: List<NeedsChoice> = emptyList(),
    snooze: Boolean = false,
    text: String? = "Delete the build folder?",
) = NeedsItem(
    key = key,
    machineId = machine,
    machineName = if (machine == "a") "Mac" else "Windows PC",
    paneKey = "p-$key",
    sessionId = "s-$key",
    chat = true,
    agent = "claude",
    rail = "asked",
    title = "pane $key",
    tab = "api",
    reason = reason,
    text = text,
    sinceMillis = since,
    live = live,
    sig = if (choices.isEmpty()) null else "sig-$key",
    choices = choices,
    canSnooze = snooze,
)

private val yesNo = listOf(NeedsChoice(1, "Yes"), NeedsChoice(2, "No"))

class NeedsModelTest {
    private val machines = listOf(MachineLive("a", "Mac", true), MachineLive("b", "Windows PC", false), MachineLive("c", "Linux", false))

    @Test
    fun sortedBySinceOldestFirstNullLast() {
        val rows = buildNeeds(listOf(need("late", since = 300), need("none"), need("early", since = 100)), machines, emptyMap())
        assertEquals(listOf("a|late".let { "late" }, "none", "early").size, rows.size)
        assertEquals(listOf("early", "late", "none"), rows.map { (it as NeedsRow.Pane).item.key })
    }

    @Test
    fun pushedRowOnlyForOfflineMachinesWithoutCachedRows() {
        val pushed = mapOf("a" to PushedCount(2, 50), "b" to PushedCount(3, 150), "c" to PushedCount(0, 10))
        val rows = buildNeeds(listOf(need("x", since = 100), need("y", machine = "b", since = 200, live = false)), machines, pushed)
        assertEquals(listOf("x", "y"), rows.map { (it as NeedsRow.Pane).item.key })
        val only = buildNeeds(listOf(need("x", since = 100)), machines, pushed)
        assertEquals(listOf("x", "pushed|b"), only.map { it.key })
        assertEquals(3, (only[1] as NeedsRow.Pushed).count)
    }

    @Test
    fun hiddenKeysAreDropped() {
        assertTrue(buildNeeds(listOf(need("x")), machines, emptyMap(), setOf("x")).isEmpty())
    }

    @Test
    fun liveCountIgnoresCachedRows() {
        assertEquals(1, liveNeedsCount(listOf(need("x"), need("y", live = false))))
    }
}

private class FakeInbox(items: List<NeedsItem>, machines: List<MachineLive>) : InboxEntry {
    val items = MutableStateFlow(items)
    private val list = MutableStateFlow(machines)

    override fun machines(): Flow<List<MachineLive>> = list

    override fun needs(): Flow<List<NeedsItem>> = items.map { it }

    @Composable
    override fun Machine(machineId: String, onOpen: (InboxTarget) -> Unit, actions: @Composable () -> Unit) = Unit
}

private class FakeNeeds(var failure: CommandError? = null) : NeedsSource {
    val calls = mutableListOf<String>()

    override fun commands(machineId: String): MachineCommands = object : MachineCommands {
        override val link = LinkState(LinkStatus.Ready, LinkRoute.Lan)

        override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult {
            calls += "$machineId:$type:${fields?.get("minutes") ?: fields?.get("index") ?: ""}"
            return failure?.let { CommandResult.Failed(it) } ?: CommandResult.Ok(buildJsonObject { })
        }
    }
}

private val noActions = NeedsActions({}, {}, {}, {}, { _, _ -> }, {})

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class NeedsYouUiTest {
    @get:Rule
    val rule = createComposeRule()

    private val machines = listOf(MachineLive("a", "Mac", true), MachineLive("b", "Windows PC", false))

    private fun vm(items: List<NeedsItem>, source: NeedsSource = FakeNeeds(), pushed: Map<String, Pair<Int, Long>> = emptyMap(), undo: Long = 100) =
        NeedsYouViewModel(FakeInbox(items, machines), source, { pushed }, { 1_000_000L }, undo)

    private fun waitFor(tag: String) = rule.waitUntil(5_000) { rule.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty() }

    @Test
    fun snoozeSendsWsSnoozeAndHidesRow() {
        val source = FakeNeeds()
        val model = vm(listOf(need("x", choices = yesNo, snooze = true, since = 5)), source)
        rule.setContent { OrreryTheme(darkTheme = true) { NeedsYouScreen(model, { 1_000_000L }, NeedsActions({}, {}, {}, {}, model::pick, model::snooze)) } }
        waitFor("needs-snooze")
        rule.onNodeWithTag("needs-snooze").performClick()
        rule.waitUntil(5_000) { source.calls.isNotEmpty() }
        assertEquals(listOf("a:ws.snooze:15"), source.calls)
        rule.waitUntil(5_000) { rule.onAllNodesWithTag("needs-x").fetchSemanticsNodes().isEmpty() }
    }

    @Test
    fun snoozeButtonAbsentWithoutCapAndFailureKeepsRow() {
        val source = FakeNeeds(CommandError("busy", null, null))
        val model = vm(listOf(need("x", snooze = false), need("y", snooze = true, since = 9)), source)
        rule.setContent { OrreryTheme(darkTheme = true) { NeedsYouScreen(model, { 1_000_000L }, NeedsActions({}, {}, {}, {}, model::pick, model::snooze)) } }
        waitFor("needs-snooze")
        assertEquals(1, rule.onAllNodesWithTag("needs-snooze").fetchSemanticsNodes().size)
        rule.onNodeWithTag("needs-snooze").performClick()
        rule.waitUntil(5_000) { source.calls.isNotEmpty() }
        assertEquals(2, rule.onAllNodesWithTag("needs-open").fetchSemanticsNodes().size)
    }

    @Test
    fun choiceSendsMenuOnlyAfterUndoWindow() {
        val source = FakeNeeds()
        val model = vm(listOf(need("x", choices = yesNo)), source)
        rule.setContent { OrreryTheme(darkTheme = true) { NeedsYouScreen(model, { 1_000_000L }, NeedsActions({}, {}, {}, {}, model::pick, model::snooze)) } }
        waitFor("needs-pick-2")
        rule.onNodeWithTag("needs-pick-2").performClick()
        assertTrue(source.calls.isEmpty())
        org.robolectric.shadows.ShadowLooper.idleMainLooper(400, java.util.concurrent.TimeUnit.MILLISECONDS)
        rule.waitUntil(5_000) { source.calls.isNotEmpty() }
        assertEquals(listOf("a:ws.menu:2"), source.calls)
    }

    @Test
    fun openCallbacksReceiveItemAndMachine() {
        val opened = mutableListOf<String>()
        val model = vm(listOf(need("x", since = 5)), pushed = mapOf("b" to (2 to 100L)))
        rule.setContent {
            OrreryTheme(darkTheme = true) {
                NeedsYouScreen(model, { 1_000_000L }, NeedsActions({}, {}, { opened += it.paneKey }, { opened += "machine-$it" }, { _, _ -> }, {}))
            }
        }
        waitFor("needs-open")
        waitFor("needs-pushed|b")
        rule.onNodeWithTag("needs-open").performClick()
        rule.onNodeWithTag("needs-pushed|b").performClick()
        assertEquals(listOf("p-x", "machine-b"), opened)
    }
}

abstract class NeedsShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(dark: Boolean, items: List<NeedsItem>, pushed: Map<String, Pair<Int, Long>>, name: String) {
        val machines = listOf(MachineLive("a", "Mac", true), MachineLive("b", "Windows PC", false))
        val model = NeedsYouViewModel(FakeInbox(items, machines), FakeNeeds(), { pushed }, { 1_000_000L })
        rule.mainClock.autoAdvance = false
        rule.setContent {
            OrreryTheme(darkTheme = dark) { NeedsYouScreen(model, { 1_000_000L }, noActions, Modifier.fillMaxSize().background(Orrery.colors.canvas)) }
        }
        rule.waitUntil(10_000) {
            shadowOf(Looper.getMainLooper()).idle()
            !model.ui.value.loading && model.ui.value.rows.size == items.size + pushed.size
        }
        rule.mainClock.advanceTimeBy(600)
        rule.onRoot().captureRoboImage("src/test/screenshots/needs_${name}_${if (dark) "dark" else "light"}_$suffix.png")
    }
}

private val fullList = listOf(
    need("1", since = 1_000_000L - 25 * 60_000L, choices = yesNo, snooze = true),
    need("2", machine = "b", since = 1_000_000L - 3 * 3_600_000L, live = false, reason = "failed", text = null),
)

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class NeedsShotsEnTest : NeedsShots("en") {
    @Test fun listDark() = shoot(true, fullList, emptyMap(), "list")

    @Test fun pushedLight() = shoot(false, emptyList(), mapOf("b" to (2 to 900_000L)), "pushed")
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h640dp-xxhdpi")
class NeedsShotsViTest : NeedsShots("vi") {
    @Test fun listLight() = shoot(false, fullList, emptyMap(), "list")

    @Test fun emptyDark() = shoot(true, emptyList(), emptyMap(), "empty")
}

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class LauncherBadgeTest {
    private val context: Context = ApplicationProvider.getApplicationContext()

    private fun posted() = shadowOf(context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager).allNotifications

    @Test
    fun badgeNotificationCarriesCountAndClearsAtZero() {
        val badge = LauncherBadge(context)
        badge.set(3)
        assertEquals(3, posted().single().number)
        badge.set(5)
        assertEquals(5, posted().single().number)
        badge.set(0)
        assertTrue(posted().isEmpty())
    }
}
