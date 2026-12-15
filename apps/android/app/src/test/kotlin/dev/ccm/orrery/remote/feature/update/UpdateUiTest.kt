package dev.ccm.orrery.remote.feature.update

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkError
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkInstallState
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkPhase
import dev.ccm.orrery.remote.feature.apkinstall.ui.ApkInstallPanel
import dev.ccm.orrery.remote.feature.apkinstall.ui.ApkSheetActions
import dev.ccm.orrery.remote.feature.update.domain.ReleaseApk
import dev.ccm.orrery.remote.feature.update.domain.ReleaseInfo
import dev.ccm.orrery.remote.feature.update.engine.UpdatePhase
import dev.ccm.orrery.remote.feature.update.engine.UpdateState
import dev.ccm.orrery.remote.feature.update.ui.UpdateBanner
import dev.ccm.orrery.remote.feature.update.ui.UpdateTile
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private const val SHA = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
private val apk = ReleaseApk("Orrery-Remote-4.2.0.apk", 48_000_000, "https://github.com/a/b/x.apk", SHA)
private val release = ReleaseInfo("4.2.0", "Fixes\n- chat scroll\n- quick commands", "https://github.com/a/b/releases/tag/v4.2.0", apk)
private val available = UpdateState(UpdatePhase.Available, "4.1.0", "4.1.0", release)
private val actions = ApkSheetActions({}, {}, {}, {})

abstract class UpdateShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(dark: Boolean, state: UpdateState, name: String, panel: ApkInstallState? = ApkInstallState(ApkPhase.Idle), banner: Boolean = false) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            OrreryTheme(darkTheme = dark) {
                Column(Modifier.fillMaxSize().background(Orrery.colors.canvas).padding(16.dp)) {
                    if (banner) UpdateBanner("4.2.0", {}, {}, Modifier.padding(bottom = 12.dp))
                    UpdateTile(state, {}) { if (panel != null) ApkInstallPanel(panel, actions) }
                }
            }
        }
        rule.mainClock.advanceTimeBy(300)
        rule.onRoot().captureRoboImage("src/test/screenshots/update_${name}_${if (dark) "dark" else "light"}_$suffix.png")
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class UpdateShotsEnTest : UpdateShots("en") {
    @Test fun availableDark() = shoot(true, available, "available", banner = true)

    @Test fun downloadingLight() = shoot(false, available, "downloading", ApkInstallState(ApkPhase.Downloading, 12_000_000, 48_000_000))

    @Test fun failedDark() = shoot(true, available, "failed", ApkInstallState(ApkPhase.Failed, error = ApkError.Sha))

    @Test fun upToDateLight() = shoot(false, UpdateState(UpdatePhase.UpToDate, "4.2.0", "4.2.0"), "uptodate", null)
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h640dp-xxhdpi")
class UpdateShotsViTest : UpdateShots("vi") {
    @Test fun availableLight() = shoot(false, available, "available", banner = true)
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class UpdateTileTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun noApkOrDigestShowsNoteInsteadOfInstall() {
        rule.setContent {
            OrreryTheme(darkTheme = true) { UpdateTile(available.copy(release = release.copy(apk = null)), {}) { error("panel must not show") } }
        }
        rule.onNodeWithTag("upd-no-apk").assertExists()
    }

    @Test
    fun missingDigestBlocksInstall() {
        rule.setContent {
            OrreryTheme(darkTheme = true) { UpdateTile(available.copy(release = release.copy(apk = apk.copy(sha256 = null))), {}) { error("panel must not show") } }
        }
        rule.onNodeWithTag("upd-no-digest").assertExists()
    }

    @Test
    fun checkButtonAndBannerCallbacks() {
        val log = mutableListOf<String>()
        rule.setContent {
            OrreryTheme(darkTheme = true) {
                Column {
                    UpdateBanner("4.2.0", { log += "open" }, { log += "dismiss" })
                    UpdateTile(UpdateState(UpdatePhase.UpToDate, "4.2.0", "4.2.0"), { log += "check" }) {}
                }
            }
        }
        rule.onNodeWithTag("upd-banner").performClick()
        rule.onNodeWithTag("upd-banner-close").performClick()
        rule.onNodeWithTag("upd-check").performClick()
        assertEquals(listOf("open", "dismiss", "check"), log)
    }

    @Test
    fun panelButtonsFollowPhase() {
        val log = mutableListOf<String>()
        val a = ApkSheetActions({ log += "start" }, { log += "cancel" }, { log += "settings" }, {})
        var state = ApkInstallState(ApkPhase.Idle)
        rule.setContent { OrreryTheme(darkTheme = true) { ApkInstallPanel(state, a) } }
        rule.onNodeWithTag("upd-install").performClick()
        assertEquals(listOf("start"), log)
    }
}
