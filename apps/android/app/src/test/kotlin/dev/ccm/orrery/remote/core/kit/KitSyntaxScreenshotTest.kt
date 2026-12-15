package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@Composable
private fun SyntaxSection() {
    val c = Orrery.colors
    val samples = listOf(
        "plain text" to c.wellInk,
        "// comment" to c.synComment,
        "keyword fun val" to c.synKeyword,
        "\"string\"" to c.synString,
        "42 true null" to c.synNumber,
        "TypeName" to c.synType,
        "attribute: key" to c.synAttr,
        "@Meta <tag>" to c.synMeta,
    )
    Column(Modifier.fillMaxWidth().background(c.well).padding(12.dp)) {
        for ((text, color) in samples) Text(text = text, style = Orrery.type.mono.copy(color = color))
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h300dp-xxhdpi")
class KitSyntaxScreenshotTest {
    @get:Rule
    val rule = createComposeRule()

    private fun shoot(dark: Boolean) {
        rule.mainClock.autoAdvance = false
        rule.setContent { GalleryFrame(dark) { SyntaxSection() } }
        rule.mainClock.advanceTimeBy(500)
        rule.onRoot().captureRoboImage("src/test/screenshots/kit_syntax_${if (dark) "dark" else "light"}_en.png")
    }

    @Test fun syntaxLight() = shoot(false)

    @Test fun syntaxDark() = shoot(true)
}
