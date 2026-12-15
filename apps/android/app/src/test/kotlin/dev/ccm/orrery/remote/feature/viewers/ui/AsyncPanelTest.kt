package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.material3.Text
import androidx.compose.runtime.getValue
import androidx.compose.runtime.collectAsState
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.viewers.domain.AsyncLoader
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerFailure
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.delay
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestCoroutineScheduler
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class AsyncPanelTest {
    @get:Rule
    val rule = createComposeRule()

    private val scheduler = TestCoroutineScheduler()
    private val scope = CoroutineScope(StandardTestDispatcher(scheduler))

    private fun settle(millis: Long = 0) {
        if (millis > 0) scheduler.advanceTimeBy(millis)
        scheduler.runCurrent()
        rule.waitForIdle()
        scheduler.runCurrent()
        rule.waitForIdle()
    }

    private fun show(loader: AsyncLoader<String>) {
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                val state by loader.state.collectAsState()
                AsyncPanel(state, loader::reload) { Text(it) }
            }
        }
        settle()
    }

    @Test
    fun slowLoadShowsShimmerThenTimeoutErrorWithRetryInPlace() {
        var slow = true
        val loader = AsyncLoader(scope, { if (slow) delay(60_000) ; "payload" }, timeoutMillis = 5_000)
        show(loader)
        rule.onNodeWithTag("async-panel").assertIsDisplayed()
        rule.onAllNodesWithText("Retry").assertCountEquals(0)
        settle(5_100)
        rule.onNodeWithText("The computer did not answer in time.").assertIsDisplayed()
        slow = false
        rule.onNodeWithText("Retry").performClick()
        settle()
        rule.onNodeWithText("payload").assertIsDisplayed()
        rule.onAllNodesWithText("Retry").assertCountEquals(0)
    }

    @Test
    fun errorAfterDataKeepsContentAndShowsInlineRetry() {
        var fail = false
        val loader = AsyncLoader(scope, { if (fail) throw ViewerFailure("busy") else "kept" })
        show(loader)
        rule.onNodeWithText("kept").assertIsDisplayed()
        fail = true
        loader.reload()
        settle()
        rule.onNodeWithText("kept").assertIsDisplayed()
        rule.onNodeWithText("The pane is busy. Try again in a moment.").assertIsDisplayed()
        fail = false
        rule.onNodeWithText("Retry").performClick()
        settle()
        rule.onAllNodesWithText("Retry").assertCountEquals(0)
    }
}
