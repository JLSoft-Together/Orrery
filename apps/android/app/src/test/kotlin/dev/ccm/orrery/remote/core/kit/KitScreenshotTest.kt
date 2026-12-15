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

abstract class KitShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(name: String, dark: Boolean, section: @Composable () -> Unit) {
        rule.mainClock.autoAdvance = false
        rule.setContent { GalleryFrame(dark) { section() } }
        rule.mainClock.advanceTimeBy(500)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/kit_${name}_${mode}_$suffix.png")
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h900dp-xxhdpi")
class KitScreenshotEnTest : KitShots("en") {
    @Test fun buttonsLight() = shoot("buttons", false) { ButtonsSection() }
    @Test fun chipsDark() = shoot("chips", true) { ChipsSection() }
    @Test fun chipsLight() = shoot("chips", false) { ChipsSection() }
    @Test fun cardsLight() = shoot("cards", false) { CardsSection() }
    @Test fun listDark() = shoot("list", true) { ListSection() }
    @Test fun listLight() = shoot("list", false) { ListSection() }
    @Test fun bannerDark() = shoot("banner", true) { BannerSection() }
    @Test fun statesLight() = shoot("states", false) { StatesSection() }
    @Test fun skeletonDark() = shoot("skeleton", true) { SkeletonSection() }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h900dp-xxhdpi")
class KitScreenshotViTest : KitShots("vi") {
    @Test fun bannerLight() = shoot("banner", false) { BannerSection() }
    @Test fun statesDark() = shoot("states", true) { StatesSection() }
}
