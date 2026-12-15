package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.workspace.domain.TabInfo
import dev.ccm.orrery.remote.feature.workspace.domain.WorkspaceModel
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

abstract class WorkspaceShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(name: String, dark: Boolean, content: @Composable () -> Unit) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { content() } }
        rule.mainClock.advanceTimeBy(500)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/workspace_${name}_${mode}_$suffix.png")
    }

    @Composable
    protected fun tab(ui: WorkspaceUi) {
        WorkspaceTab(ui, SWITCH_ROWS, { NOW }, Taps().actions())
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class WorkspaceShotsEnTest : WorkspaceShots("en") {
    @Test fun gridLight() = shoot("grid", false) { tab(readyUi(grid = true)) }

    @Test fun gridDark() = shoot("grid", true) { tab(readyUi(grid = true)) }

    @Test fun missionLight() = shoot("mission", false) { MissionBody(readyUi(), MissionActions({}, {}, Taps().handlers())) }

    @Test fun singleLight() = shoot("single", false) { tab(readyUi()) }

    @Test fun offlineLight() = shoot("offline", false) { tab(offlineUi()) }

    @Test fun loadingLight() = shoot("loading", false) {
        tab(uiOf(dev.ccm.orrery.remote.feature.workspace.data.WorkspaceFeed("Mac", dev.ccm.orrery.remote.remote.link.LinkState(), viewOf(workspace = null, updatedAt = null))))
    }

    @Test fun actionsSheetLight() = shoot("actions", false) {
        val model = WorkspaceModel.parse(sampleWorkspace())
        val tab: TabInfo = model.tabs.first()
        Box(Modifier.background(Orrery.colors.surface)) {
            ActionsList(ActionTarget(tab, tab.panes[1]), model, full = true) {}
        }
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h800dp-xxhdpi")
class WorkspaceShotsViTest : WorkspaceShots("vi") {
    @Test fun gridLight() = shoot("grid", false) { tab(readyUi(grid = true)) }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w1000dp-h700dp-xxhdpi")
class WorkspaceShotsTabletTest : WorkspaceShots("en") {
    @Test fun splitLight() = shoot("tablet", false) { tab(readyUi()) }
}
