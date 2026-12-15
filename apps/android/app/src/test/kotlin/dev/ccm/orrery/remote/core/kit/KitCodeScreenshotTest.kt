package dev.ccm.orrery.remote.core.kit

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import com.github.takahirom.roborazzi.captureRoboImage
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@Composable
private fun CodeSection() {
    OrreryCodeBlock(
        code = "fun redirect(uri: String): String {\n    return uri.trimEnd('/')\n}\n\nval veryLongLineThatScrollsHorizontallyInsteadOfWrapping = redirect(\"https://example.com/oauth/callback/google\")",
        lang = "kotlin",
        copyLabel = "Copy",
        onCopy = {},
    )
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h300dp-xxhdpi")
class KitCodeScreenshotTest {
    @get:Rule
    val rule = createComposeRule()

    private fun shoot(dark: Boolean) {
        rule.mainClock.autoAdvance = false
        rule.setContent { GalleryFrame(dark) { CodeSection() } }
        rule.mainClock.advanceTimeBy(500)
        rule.onRoot().captureRoboImage("src/test/screenshots/kit_code_${if (dark) "dark" else "light"}_en.png")
    }

    @Test fun codeLight() = shoot(false)

    @Test fun codeDark() = shoot(true)
}
