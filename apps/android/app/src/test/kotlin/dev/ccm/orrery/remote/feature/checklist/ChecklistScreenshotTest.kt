package dev.ccm.orrery.remote.feature.checklist

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.checklist.domain.ChecklistData
import dev.ccm.orrery.remote.feature.checklist.ui.ChecklistActions
import dev.ccm.orrery.remote.feature.checklist.ui.ChecklistContent
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

abstract class ChecklistShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    @Composable
    protected fun screen(state: String = "pass") {
        val data = ChecklistData.parse(
            listData(
                items = listOf(
                    item("t1", "Write the tests", false),
                    item("t2", "Update the changelog", true, "agent"),
                    item("t3", "Ask for a review before merging the release branch", false),
                ),
                state = state,
                head = "bbb2222",
                checkHead = "bbb2222",
            ),
        )
        androidx.compose.foundation.layout.Box(Modifier.fillMaxSize().background(Orrery.colors.canvas)) {
            ChecklistContent(data, canFull = true, starting = false, actions = ChecklistActions({ _, _ -> }, {}))
        }
    }

    protected fun shoot(dark: Boolean, state: String = "pass") {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { screen(state) } }
        rule.mainClock.advanceTimeBy(500)
        rule.onRoot().captureRoboImage("src/test/screenshots/checklist_${if (dark) "dark" else "light"}_$suffix.png")
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h560dp-xxhdpi")
class ChecklistShotsEnTest : ChecklistShots("en") {
    @Test fun light() = shoot(false)

    @Test fun dark() = shoot(true)
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h560dp-xxhdpi")
class ChecklistShotsViTest : ChecklistShots("vi") {
    @Test fun light() = shoot(false, "fail")
}
