package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKey
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKeysConfig
import dev.ccm.orrery.remote.feature.terminal.domain.PaneKeyKind
import dev.ccm.orrery.remote.feature.terminal.domain.StickyMods
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

abstract class ExtraKeysShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    private fun shoot(name: String, dark: Boolean, content: @Composable () -> Unit) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { Column(Modifier.width(360.dp).background(Orrery.colors.canvas).padding(vertical = 8.dp)) { content() } } }
        rule.mainClock.advanceTimeBy(600)
        rule.onRoot().captureRoboImage("src/test/screenshots/keys_${name}_${if (dark) "dark" else "light"}_$suffix.png")
    }

    protected fun row(dark: Boolean) = shoot("row", dark) {
        ExtraKeysRow(ExtraKey.SCROLLING, StickyMods().toggleCtrl(), enabled = true, onKey = {}, onEdit = {})
        ExtraKeysRow(ExtraKeysConfig.SHELL_DEFAULT, StickyMods(), enabled = true, onKey = {}, onEdit = {})
    }

    protected fun sheet(dark: Boolean) = shoot("sheet", dark) {
        ExtraKeysSheetBody(PaneKeyKind.Shell, ExtraKeysConfig.SHELL_DEFAULT.take(5), onChange = {}, onReset = {})
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h1400dp-xxhdpi")
class ExtraKeysShotsEnTest : ExtraKeysShots("en") {
    @Test fun rowLight() = row(false)

    @Test fun rowDark() = row(true)

    @Test fun sheetLight() = sheet(false)

    @Test fun sheetDark() = sheet(true)
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h1400dp-xxhdpi")
class ExtraKeysShotsViTest : ExtraKeysShots("vi") {
    @Test fun sheetLight() = sheet(false)
}
