package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import dev.ccm.orrery.remote.core.draft.ChatDrafts
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.viewers.FakeViewerSource
import dev.ccm.orrery.remote.feature.viewers.ROOT
import dev.ccm.orrery.remote.feature.viewers.arr
import dev.ccm.orrery.remote.feature.viewers.okReply
import dev.ccm.orrery.remote.feature.viewers.roleHello
import dev.ccm.orrery.remote.feature.viewers.ui.run.RunLogScreen
import dev.ccm.orrery.remote.feature.viewers.ui.run.RunLogViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.run.RunScreen
import dev.ccm.orrery.remote.feature.viewers.ui.run.RunViewModel
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestCoroutineScheduler
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@OptIn(ExperimentalCoroutinesApi::class)
class RunHarness(role: String = "full") {
    val scheduler = TestCoroutineScheduler()
    val dispatcher = StandardTestDispatcher(scheduler)
    private val scope = TestScope(dispatcher)
    val source = FakeViewerSource(scope.backgroundScope)
    val drafts = ChatDrafts()

    init {
        Dispatchers.setMain(dispatcher)
        source.view.value = MachineView(hello = roleHello(role))
        source.commands.on("run.configs") {
            okReply(arr(buildJsonObject { put("id", "c1"); put("name", "Debug app"); put("type", "gradle") }, buildJsonObject { put("id", "c2"); put("name", "Release"); put("type", "gradle") }))
        }
        source.commands.on("run.devices") { okReply(arr(buildJsonObject { put("id", "d1"); put("name", "Pixel 8"); put("state", "ready") })) }
        source.commands.on("run.sessions") {
            okReply(
                arr(
                    buildJsonObject { put("id", "s1"); put("configName", "Debug app"); put("state", "running"); put("cwd", ROOT); put("deviceName", "Pixel 8"); put("progress", "Hot reload ok") },
                    buildJsonObject { put("id", "s2"); put("configName", "Release"); put("state", "failed"); put("cwd", ROOT) },
                ),
            )
        }
        source.commands.on("run.log") {
            okReply(
                buildJsonObject {
                    put("known", true)
                    put("last", 6)
                    put(
                        "lines",
                        buildJsonArray {
                            add(buildJsonObject { put("n", 1); put("text", "> Task :app:compileDebugKotlin"); put("stream", "build") })
                            add(buildJsonObject { put("n", 2); put("text", "warning: deprecated api"); put("stream", "build"); put("level", "W") })
                            add(buildJsonObject { put("n", 3); put("text", "I/App: started"); put("stream", "logcat") })
                            add(buildJsonObject { put("n", 4); put("text", "E/AndroidRuntime: FATAL EXCEPTION: main"); put("stream", "logcat"); put("level", "E") })
                            add(buildJsonObject { put("n", 5); put("text", "    at com.orrery.Main.run(Main.kt:12)"); put("stream", "logcat") })
                            add(buildJsonObject { put("n", 6); put("text", "Caused by: java.lang.IllegalStateException"); put("stream", "logcat") })
                        },
                    )
                },
            )
        }
    }

    fun run() = RunViewModel("m", ROOT, source)

    fun log() = RunLogViewModel("m", "s1", ROOT, source, drafts) { "fix the crash" }

    fun settle(rule: androidx.compose.ui.test.junit4.ComposeContentTestRule) {
        scheduler.runCurrent()
        rule.waitForIdle()
        scheduler.runCurrent()
        rule.waitForIdle()
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class RunScreensTest {
    @get:Rule
    val rule = createComposeRule()

    private var h = RunHarness()

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun show(content: @Composable () -> Unit) {
        rule.setContent { OrreryTheme(darkTheme = false) { content() } }
        h.settle(rule)
    }

    @Test
    fun liveSessionShowsControlsAndTheFinishedOneDoesNot() {
        show { RunScreen(h.run(), onBack = {}, onOpenLog = {}) }
        rule.onNodeWithTag("run-config").assertIsDisplayed()
        rule.onNodeWithTag("run-start").assertIsDisplayed()
        rule.onNodeWithTag("run-session-s1").assertIsDisplayed()
        rule.onAllNodesWithTag("run-stop").assertCountEquals(1)
        rule.onAllNodesWithTag("run-hot").assertCountEquals(1)
    }

    @Test
    fun startSendsTheChosenConfig() {
        show { RunScreen(h.run(), onBack = {}, onOpenLog = {}) }
        rule.onNodeWithTag("run-start").performClick()
        h.settle(rule)
        assertEquals(1, h.source.commands.count("run.start"))
    }

    @Test
    fun stopAndHotReloadReachTheDesktop() {
        show { RunScreen(h.run(), onBack = {}, onOpenLog = {}) }
        rule.onNodeWithTag("run-hot").performClick()
        h.settle(rule)
        rule.onNodeWithTag("run-stop").performClick()
        h.settle(rule)
        assertEquals(1, h.source.commands.count("run.reload"))
        assertEquals(1, h.source.commands.count("run.stop"))
    }

    @Test
    fun viewRoleSeesTheLockAndCannotStart() {
        h = RunHarness(role = "view")
        show { RunScreen(h.run(), onBack = {}, onOpenLog = {}) }
        rule.onNodeWithTag("run-locked").assertIsDisplayed()
        rule.onNodeWithTag("run-start").assertIsNotEnabled()
        rule.onNodeWithTag("run-stop").assertIsNotEnabled()
    }

    @Test
    fun noConfigsShowsTheEmptyState() {
        h.source.commands.on("run.configs") { okReply(arr()) }
        show { RunScreen(h.run(), onBack = {}, onOpenLog = {}) }
        rule.onAllNodesWithTag("run-start").assertCountEquals(0)
        rule.onNodeWithTag("run-list").assertIsDisplayed()
    }

    @Test
    fun openLogHandsOverTheSession() {
        var opened: String? = null
        show { RunScreen(h.run(), onBack = {}, onOpenLog = { opened = it.id }) }
        rule.onNodeWithTag("run-session-s1").assertIsDisplayed()
        rule.onAllNodesWithTag("run-open-log")[0].performClick()
        assertNotNull(opened)
    }

    @Test
    fun logScreenMarksTheCrashAndFiltersByStream() {
        show { RunLogScreen(h.log(), title = "Debug app", onBack = {}, onOpenChat = {}) }
        rule.onNodeWithTag("run-log-list").assertIsDisplayed()
        rule.onNodeWithTag("crash-4").assertIsDisplayed()
        rule.onNodeWithTag("crash-6").assertIsDisplayed()
        rule.onAllNodesWithTag("crash-1").assertCountEquals(0)
        rule.onNodeWithTag("run-log-send-crash").assertIsDisplayed()
        rule.onNodeWithTag("run-log-stream-build").performClick()
        h.settle(rule)
        rule.onAllNodesWithTag("crash-4").assertCountEquals(0)
        rule.onAllNodesWithTag("run-log-send-crash").assertCountEquals(1)
    }

    @Test
    fun sendCrashWithNoAgentLeavesTheDraftEmpty() {
        show { RunLogScreen(h.log(), title = "Debug app", onBack = {}, onOpenChat = {}) }
        rule.onNodeWithTag("run-log-send-crash").performClick()
        h.settle(rule)
        assertEquals(null, h.drafts.peek("m", "p1"))
    }
}
