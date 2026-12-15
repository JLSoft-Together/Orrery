package dev.ccm.orrery.remote.feature.queue.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.queue.domain.QueuePhase
import dev.ccm.orrery.remote.feature.queue.domain.QueueQuestion
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private const val NOW = 10_000_000L

private fun card(
    phase: QueuePhase = QueuePhase.Ready,
    question: QueueQuestion = QueueQuestion.Plain("Run npm test in the api package?"),
    choices: List<QueueChoice> = listOf(
        QueueChoice(RemoteMenuItem(1, "Yes, run it"), primary = true),
        QueueChoice(RemoteMenuItem(2, "No, skip"), primary = false),
    ),
    hasMenu: Boolean = true,
    draft: String = "",
) = QueueCardUi(
    id = 1,
    key = "a",
    title = "Fix tests",
    agent = "claude",
    tabName = "api",
    waitingSinceMillis = NOW - 7 * 60_000L,
    phase = phase,
    question = question,
    choices = choices,
    hasMenu = hasMenu,
    draft = draft,
    pickedLabel = "Yes, run it",
    snoozeMinutes = 15,
    actionable = phase == QueuePhase.Ready,
    canResend = phase == QueuePhase.Ready || phase == QueuePhase.Unsure,
    sessionId = "s-a",
    isAgent = true,
)

private val NoCardActions = QueueCardActions({}, {}, {}, {}, {})
private val NoStageActions = QueueStageActions(NoCardActions, {}, {}, {})

abstract class QueueShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(name: String, dark: Boolean, content: @Composable () -> Unit) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            OrreryTheme(darkTheme = dark) {
                Column(Modifier.fillMaxSize().background(Orrery.colors.canvas)) {
                    OrreryTopBar(title = androidx.compose.ui.res.stringResource(dev.ccm.orrery.remote.R.string.queue_title), onBack = {}, backDescription = "")
                    Box(Modifier.fillMaxSize()) { content() }
                }
            }
        }
        rule.mainClock.advanceTimeBy(600)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/queue_${name}_${mode}_$suffix.png")
    }

    @Composable
    protected fun stage(card: QueueCardUi, cap: Boolean = true) = QueueStage(card, NOW, enabled = true, cap = cap, showHint = true, actions = NoStageActions)

    @Composable
    protected fun done(skipped: Int) = QueueDoneContent(skipped = skipped, onReview = {}, onBack = {})
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class QueueShotsEnTest : QueueShots("en") {
    @Test fun readyLight() = shoot("ready", false) { stage(card()) }

    @Test fun readyDark() = shoot("ready", true) { stage(card()) }

    @Test fun replyLight() = shoot("reply", false) {
        stage(card(question = QueueQuestion.Plain("Which branch should I push to?"), choices = emptyList(), hasMenu = false, draft = "release/2.4"))
    }

    @Test fun staleLight() = shoot("stale", false) { stage(card(phase = QueuePhase.Stale)) }

    @Test fun snoozedLight() = shoot("snoozed", false) { stage(card(phase = QueuePhase.Snoozed)) }

    @Test fun pendingDark() = shoot("pending", true) { stage(card(phase = QueuePhase.PendingUndo)) }

    @Test fun doneLight() = shoot("done", false) { done(2) }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h640dp-xxhdpi")
class QueueShotsViTest : QueueShots("vi") {
    @Test fun readyLight() = shoot("ready", false) { stage(card()) }

    @Test fun readyDark() = shoot("ready", true) { stage(card()) }

    @Test fun staleLight() = shoot("stale", false) { stage(card(phase = QueuePhase.Stale)) }
}
