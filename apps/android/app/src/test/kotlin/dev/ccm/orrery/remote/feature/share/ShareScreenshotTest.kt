package dev.ccm.orrery.remote.feature.share

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.share.domain.RawShare
import dev.ccm.orrery.remote.feature.share.ui.ShareScreen
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.resetMain
import org.junit.After
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@OptIn(ExperimentalCoroutinesApi::class)
abstract class ShareShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    private val h = ShareHarness(RawShare(type = "text", text = LONG_TEXT))

    @After
    fun tearDown() = Dispatchers.resetMain()

    protected fun shoot(dark: Boolean) {
        val vm = h.vm()
        rule.setContent { OrreryTheme(darkTheme = dark) { Content(vm) } }
        h.settle(rule)
        rule.onNodeWithTag("share-machine-m1").performClick()
        h.settle(rule)
        rule.onNodeWithTag("share-pane-p1").performClick()
        h.settle(rule)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/share_page_${mode}_$suffix.png")
    }

    @Composable
    private fun Content(vm: dev.ccm.orrery.remote.feature.share.ui.ShareViewModel) = ShareScreen(vm, onBack = {}, onOpen = {})
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h720dp-xxhdpi")
class ShareShotsEnTest : ShareShots("en") {
    @Test fun light() = shoot(false)

    @Test fun dark() = shoot(true)
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h720dp-xxhdpi")
class ShareShotsViTest : ShareShots("vi") {
    @Test fun light() = shoot(false)
}
