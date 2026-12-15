package dev.ccm.orrery.remote.feature.testdev

import android.graphics.Bitmap
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.junit4.ComposeContentTestRule
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.testdev.domain.TestApp
import dev.ccm.orrery.remote.feature.testdev.ui.TestDevScreen
import dev.ccm.orrery.remote.feature.testdev.ui.TestDevViewModel
import dev.ccm.orrery.remote.remote.store.MachineView
import java.io.ByteArrayOutputStream
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestCoroutineScheduler
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

fun realJpeg(): ByteArray {
    val bitmap = Bitmap.createBitmap(90, 200, Bitmap.Config.ARGB_8888)
    bitmap.eraseColor(0xFF4C6FFF.toInt())
    val out = ByteArrayOutputStream()
    bitmap.compress(Bitmap.CompressFormat.JPEG, 80, out)
    return out.toByteArray()
}

@OptIn(ExperimentalCoroutinesApi::class)
class TestDevHarness(role: String = "full", full: Boolean = true, val auth: RecordingAuth = RecordingAuth()) {
    val scheduler = TestCoroutineScheduler()
    val source = FakeTestDevSource()

    init {
        java.util.TimeZone.setDefault(java.util.TimeZone.getTimeZone("UTC"))
        Dispatchers.setMain(StandardTestDispatcher(scheduler))
        source.view.value = MachineView(hello = buildJsonObject { put("role", role) })
        source.on("qa.devices") { devicesReply(full = full) }
        source.on("qa.shot") { shotReply(realJpeg(), 90, 200) }
    }

    fun vm() = TestDevViewModel("m", source, auth, now = { 1_765_800_000_000L })

    fun settle(rule: ComposeContentTestRule) {
        scheduler.runCurrent()
        rule.waitForIdle()
        scheduler.runCurrent()
        rule.waitForIdle()
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h900dp-xxhdpi")
class TestDevScreensTest {
    @get:Rule
    val rule = createComposeRule()

    private var h = TestDevHarness()

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun show(onLog: (TestApp) -> Unit = {}) {
        val vm = h.vm()
        rule.setContent { OrreryTheme(darkTheme = false) { TestDevScreen(vm, onBack = {}, onOpenLog = onLog) } }
        h.settle(rule)
    }

    @Test
    fun readyDeviceGetsAllActionsOfflineOneGetsNone() {
        show()
        rule.onNodeWithTag("qd-device-d1").assertIsDisplayed()
        for (action in listOf("install", "launch", "shot", "clear", "reinstall")) rule.onNodeWithTag("qd-$action-d1").performScrollTo().assertIsEnabled()
        for (action in listOf("install", "launch", "shot", "clear", "reinstall")) rule.onNodeWithTag("qd-$action-d2").performScrollTo().assertIsNotEnabled()
    }

    @Test
    fun noShotYetMeansNoPreview() {
        show()
        rule.onAllNodesWithTag("qd-preview-d1").assertCountEquals(0)
    }

    @Test
    fun takingAShotPutsItInTheCardAndTapOpensTheViewer() {
        show()
        rule.onNodeWithTag("qd-shot-d1").performScrollTo().performClick()
        h.settle(rule)
        rule.onNodeWithTag("qd-preview-d1").performScrollTo().assertIsDisplayed()
        assertEquals(1, h.source.count("qa.shot"))
        rule.onNodeWithTag("qd-preview-d1").performClick()
        h.settle(rule)
        rule.onNodeWithTag("qd-shot-viewer").assertIsDisplayed()
    }

    @Test
    fun viewRoleSeesTheLockAndNoActionIsEnabled() {
        h = TestDevHarness(role = "view")
        show()
        rule.onNodeWithTag("qd-locked").assertIsDisplayed()
        rule.onNodeWithTag("qd-shot-d1").performScrollTo().assertIsNotEnabled()
        rule.onNodeWithTag("qd-launch-d1").performScrollTo().assertIsNotEnabled()
    }

    @Test
    fun desktopWithoutFullAccessAlsoLocks() {
        h = TestDevHarness(full = false)
        show()
        rule.onNodeWithTag("qd-locked").assertIsDisplayed()
    }

    @Test
    fun noAdbAndNoDevicesShowTheirOwnEmptyStates() {
        h.source.on("qa.devices") { devicesReply(adb = false) }
        show()
        rule.onNodeWithTag("qd-no-adb").assertIsDisplayed()
        rule.onAllNodesWithTag("qd-device-d1").assertCountEquals(0)
    }

    @Test
    fun noDevicesMessage() {
        h.source.on("qa.devices") { devicesReply(devices = kotlinx.serialization.json.JsonArray(emptyList())) }
        show()
        rule.onNodeWithTag("qd-no-devices").assertIsDisplayed()
    }

    @Test
    fun clearAsksThePhoneBeforeSending() {
        show()
        rule.onNodeWithTag("qd-clear-d1").performScrollTo().performClick()
        h.settle(rule)
        assertEquals(1, h.auth.asked)
        assertEquals(1, h.source.count("qa.act"))
    }

    @Test
    fun logButtonHandsTheSelectedBuildOver() {
        var opened: String? = null
        show { opened = it.session }
        rule.onNodeWithTag("qd-log-d1").performScrollTo().performClick()
        assertEquals("s1", opened)
    }

    @Test
    fun noBuildsShowsTheHint() {
        h.source.on("qa.devices") { devicesReply(apps = kotlinx.serialization.json.JsonArray(emptyList())) }
        show()
        rule.onNodeWithTag("qd-no-apps").assertIsDisplayed()
        rule.onNodeWithTag("qd-launch-d1").performScrollTo().assertIsNotEnabled()
    }
}
