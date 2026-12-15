package dev.ccm.orrery.remote.feature.pipeline.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.pipeline.domain.pipelineFromReply
import dev.ccm.orrery.remote.feature.pipeline.jsonOf
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private const val BOARD = """
{"ok":true,"data":{"projects":[{"name":"api","pane":"p1",
 "pipelines":[{"id":"pipeline","kind":"v120","status":"waiting","waiting":{"gate":"G2","note":"approve"},
   "phases":[{"id":"w1","status":"done"},{"id":"w2","status":"running"},{"id":"w3","status":"todo"},{"id":"w4","status":"todo"}]},
  {"id":"fix","phases":[{"id":"lint","status":"failed","note":"3 errors"}]}],
 "wps":[
  {"n":"3","report":"PARTIAL","pane":"p2","diff":{"files":2,"added":10,"removed":1,"ahead":1,"merged":false}},
  {"n":"4","pane":"p3","waiting":true},
  {"n":"5","pane":"p4"},
  {"n":"6"},
  {"n":"7","report":"DONE","diff":{"files":1,"added":1,"removed":0,"ahead":0,"merged":true}}]}]}}
"""

private fun boardUi(full: Boolean = true) = PipelineUi(
    body = PipelineBody.Content(pipelineFromReply(jsonOf(BOARD))!!),
    full = full,
)

abstract class PipelineShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(name: String, dark: Boolean, ui: PipelineUi) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            OrreryTheme(darkTheme = dark) {
                Column(Modifier.fillMaxSize().background(Orrery.colors.canvas)) {
                    OrreryTopBar(title = stringResource(R.string.pip_title), onBack = {}, backDescription = "")
                    PipelineBodyView(ui, {}, {}, BoardActions({}, {}), Modifier.weight(1f))
                }
            }
        }
        rule.mainClock.advanceTimeBy(500)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/pipeline_${name}_${mode}_$suffix.png")
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h1400dp-xxhdpi")
class PipelineShotsEnTest : PipelineShots("en") {
    @Test fun boardLight() = shoot("board", false, boardUi())

    @Test fun boardDark() = shoot("board", true, boardUi())

    @Test fun boardViewOnlyLight() = shoot("view_only", false, boardUi(full = false))

    @Test fun loadingLight() = shoot("loading", false, PipelineUi())
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h1400dp-xxhdpi")
class PipelineShotsViTest : PipelineShots("vi") {
    @Test fun boardLight() = shoot("board", false, boardUi())

    @Test fun boardDark() = shoot("board", true, boardUi())
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w1000dp-h700dp-xxhdpi")
class PipelineShotsTabletTest : PipelineShots("en") {
    @Test fun columnsLight() = shoot("tablet", false, boardUi())
}
