package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.kit.KeyCap
import dev.ccm.orrery.remote.core.kit.KeyCapState
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKey
import dev.ccm.orrery.remote.feature.terminal.domain.PaneContext
import dev.ccm.orrery.remote.feature.terminal.domain.ReadDoc
import dev.ccm.orrery.remote.feature.terminal.domain.StickyMods
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalPaneFacts
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

abstract class TerminalShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    private fun capture(name: String, dark: Boolean) {
        rule.mainClock.advanceTimeBy(600)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/terminal_${name}_${mode}_$suffix.png")
    }

    protected fun pane(dark: Boolean, context: PaneContext = ctx(pane(rail = "working"))) {
        rule.mainClock.autoAdvance = false
        val h = TerminalHarness(context)
        h.show(rule, dark = dark, height = 780)
        rule.mainClock.advanceTimeBy(100)
        h.session.write(TerminalHarness.fixture())
        capture(if (context.pane.isAsked) "permission" else "pane", dark)
    }

    protected fun read(dark: Boolean) {
        rule.mainClock.autoAdvance = false
        val doc = ReadDoc.build("\u001b[32m$ npm test\u001b[0m\n> orrery@1.0 test\nPASS src/a.test.ts\nFAIL src/b.test.ts\n  Error: expected 2 to be 3\n    at b.test.ts:12\n\nTests: 1 failed, 1 passed")
        rule.setContent {
            OrreryTheme(darkTheme = dark) {
                Box(Modifier.width(360.dp).height(560.dp)) { ReadPage(doc, "agent", onBack = {}, onCopied = {}) }
            }
        }
        capture("read", dark)
    }

    protected fun keys(dark: Boolean) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            OrreryTheme(darkTheme = dark) {
                Column(Modifier.width(360.dp).background(Orrery.colors.canvas)) {
                    ExtraKeysRow(ExtraKey.SCROLLING, StickyMods().toggleCtrl().toggleAlt().toggleAlt(), enabled = true, onKey = { _: ExtraKey -> }, onEdit = {})
                    ExtraKeysRow(ExtraKey.SCROLLING, StickyMods(), enabled = false, onKey = {}, onEdit = {})
                    KeyCap("esc", onClick = {}, label = "Esc", state = KeyCapState.Plain)
                }
            }
        }
        capture("keys", dark)
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h780dp-xxhdpi")
class TerminalScreenshotEnTest : TerminalShots("en") {
    @Test fun paneLight() = pane(false)

    @Test fun paneDark() = pane(true)

    @Test fun permissionLight() = pane(false, PaneContext(pane(rail = "asked", waitText = "Bash: rm -rf build"), TerminalPaneFacts(tool = "Bash", toolSummary = "rm -rf build"), READY))

    @Test fun readLight() = read(false)

    @Test fun keysLight() = keys(false)

    @Test fun keysDark() = keys(true)
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h780dp-xxhdpi")
class TerminalScreenshotViTest : TerminalShots("vi") {
    @Test fun paneLight() = pane(false)
}
