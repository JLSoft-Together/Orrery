package dev.ccm.orrery.remote.feature.apkinstall

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkError
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkInstallState
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkOffer
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkPhase
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkRoute
import dev.ccm.orrery.remote.feature.apkinstall.ui.ApkInstallSheet
import dev.ccm.orrery.remote.feature.apkinstall.ui.ApkSheetActions
import dev.ccm.orrery.remote.feature.apkinstall.ui.ApkSheetUi
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private val sampleOffer = ApkOffer(
    urls = listOf("http://192.168.1.5:8080/a.apk"),
    size = 48_500_000,
    sha256 = "a".repeat(64),
    exp = 1,
    app = "Orrery Demo",
    variant = "debug",
    version = "4.2.0 (420)",
    notes = "Fix chat scroll, new quick commands",
)

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class ApkSheetTest {
    @get:Rule
    val rule = createComposeRule()

    private val log = mutableListOf<String>()
    private val actions = ApkSheetActions({ log += "start" }, { log += "cancel" }, { log += "settings" }, { log += "close" })

    @Test
    fun buttonsFollowPhase() {
        var ui by mutableStateOf(ApkSheetUi(sampleOffer, ApkInstallState(ApkPhase.Idle), null))
        rule.setContent { OrreryTheme(darkTheme = true) { ApkInstallSheet(ui, actions) } }
        rule.onNodeWithTag("apk-start").performClick()
        ui = ApkSheetUi(sampleOffer, ApkInstallState(ApkPhase.Downloading, 10, 100), ApkRoute.Relay)
        rule.onNodeWithTag("apk-cancel").performClick()
        rule.onNodeWithTag("apk-route").assertExists()
        ui = ApkSheetUi(sampleOffer, ApkInstallState(ApkPhase.NeedPermission), null)
        rule.onNodeWithTag("apk-settings").performClick()
        ui = ApkSheetUi(sampleOffer, ApkInstallState(ApkPhase.Failed, error = ApkError.Sha), ApkRoute.Wifi)
        rule.onNodeWithTag("apk-status").assertTextContains("SHA-256", substring = true)
        rule.onNodeWithTag("apk-start").performClick()
        assertEquals(listOf("start", "cancel", "settings", "start"), log)
    }
}

abstract class ApkShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(dark: Boolean, state: ApkInstallState, route: ApkRoute?, name: String) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            OrreryTheme(darkTheme = dark) {
                Column(Modifier.fillMaxSize().background(Orrery.colors.surface)) {
                    ApkInstallSheet(ApkSheetUi(sampleOffer, state, route), ApkSheetActions({}, {}, {}, {}))
                }
            }
        }
        rule.mainClock.advanceTimeBy(300)
        rule.onRoot().captureRoboImage("src/test/screenshots/apk_${name}_${if (dark) "dark" else "light"}_$suffix.png")
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class ApkShotsEnTest : ApkShots("en") {
    @Test fun idleDark() = shoot(true, ApkInstallState(ApkPhase.Idle), null, "idle")

    @Test fun downloadingLight() = shoot(false, ApkInstallState(ApkPhase.Downloading, 30, 100), ApkRoute.Wifi, "downloading")

    @Test fun failedDark() = shoot(true, ApkInstallState(ApkPhase.Failed, error = ApkError.Expired), ApkRoute.Relay, "failed")
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h640dp-xxhdpi")
class ApkShotsViTest : ApkShots("vi") {
    @Test fun idleLight() = shoot(false, ApkInstallState(ApkPhase.Idle), null, "idle")
}
