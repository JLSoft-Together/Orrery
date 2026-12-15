package dev.ccm.orrery.remote.feature.away

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.away.domain.AwayGroup
import dev.ccm.orrery.remote.feature.away.domain.AwaySummary
import dev.ccm.orrery.remote.feature.away.ui.AwayCard
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private val sample = AwaySummary(
    since = 0,
    until = 95 * 60_000L,
    done = listOf("a", "b"),
    waiting = listOf("c"),
    failed = listOf("d"),
    completedAgents = 3,
    compactions = 1,
    compactIds = listOf("a"),
    agentDoneIds = listOf("a"),
    partial = true,
)

abstract class AwayShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(dark: Boolean, selected: AwayGroup?, name: String) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            OrreryTheme(darkTheme = dark) {
                Column(Modifier.fillMaxSize().background(Orrery.colors.canvas).padding(16.dp)) {
                    AwayCard(sample, selected, {}, {}, clockLabel = { "08:30" })
                }
            }
        }
        rule.mainClock.advanceTimeBy(300)
        rule.onRoot().captureRoboImage("src/test/screenshots/away_${name}_${if (dark) "dark" else "light"}_$suffix.png")
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class AwayShotsEnTest : AwayShots("en") {
    @Test fun cardDark() = shoot(true, null, "card")

    @Test fun selectedLight() = shoot(false, AwayGroup.Waiting, "selected")
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h640dp-xxhdpi")
class AwayShotsViTest : AwayShots("vi") {
    @Test fun cardLight() = shoot(false, null, "card")
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class AwayCardTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun chipsFollowCountsAndSeenCallsBack() {
        val log = mutableListOf<String>()
        var selected by mutableStateOf<AwayGroup?>(null)
        rule.setContent {
            OrreryTheme(darkTheme = true) {
                AwayCard(sample, selected, { selected = it; log += it.name }, { log += "seen" }, clockLabel = { "08:30" })
            }
        }
        rule.onNodeWithTag("away-chip-Waiting").performClick()
        rule.onNodeWithTag("away-chip-Compact").performClick()
        rule.onNodeWithTag("away-partial").assertExists()
        rule.onNodeWithTag("away-seen").performClick()
        assertEquals(listOf("Waiting", "Compact", "seen"), log)
        rule.onNodeWithTag("away-chip-AgentsFailed").assertDoesNotExist()
    }
}
