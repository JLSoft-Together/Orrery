package dev.ccm.orrery.remote.feature.lock

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.lock.domain.AppLock
import dev.ccm.orrery.remote.feature.lock.domain.LOCK_ENABLED_KEY
import dev.ccm.orrery.remote.feature.lock.domain.LockTimeout
import dev.ccm.orrery.remote.feature.lock.domain.MonotonicClock
import dev.ccm.orrery.remote.feature.lock.ui.LockControls
import dev.ccm.orrery.remote.feature.lock.ui.LockControlsActions
import dev.ccm.orrery.remote.feature.lock.ui.LockControlsState
import dev.ccm.orrery.remote.feature.lock.ui.LockGate
import dev.ccm.orrery.remote.feature.lock.ui.LockScreen
import dev.ccm.orrery.remote.feature.lock.ui.LockScreenActions
import dev.ccm.orrery.remote.feature.lock.ui.LockScreenState
import dev.ccm.orrery.remote.remote.command.AuthOutcome
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private fun lockWith(auth: FakeDeviceAuth, kv: MemorySecureKv = MemorySecureKv()): AppLock {
    val lock = AppLock(auth, kv, CoroutineScope(SupervisorJob() + Dispatchers.Main), { 0L }, MonotonicClock { 0L })
    runBlocking { lock.load() }
    return lock
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class LockGateTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun gateAsksOnShowAndRevealsContentAfterSuccess() {
        val auth = FakeDeviceAuth(AuthOutcome.Success)
        val lock = lockWith(auth)
        rule.setContent { OrreryTheme(darkTheme = true) { LockGate(lock) { Text("secret", Modifier.testTag("content")) } } }
        rule.waitUntil(3_000) { !lock.state.value.locked }
        rule.waitForIdle()
        assertEquals(1, auth.calls)
        assertTrue(rule.onAllNodes(hasTestTag("lock-screen")).fetchSemanticsNodes().isEmpty())
        rule.onNodeWithTag("content").assertIsDisplayed()
    }

    @Test
    fun cancelledStaysLockedAndTapAsksAgain() {
        val auth = FakeDeviceAuth(AuthOutcome.Cancelled)
        val lock = lockWith(auth)
        rule.setContent { OrreryTheme(darkTheme = true) { LockGate(lock) { Text("secret", Modifier.testTag("content")) } } }
        rule.waitUntil(3_000) { lock.state.value.last == AuthOutcome.Cancelled }
        rule.waitForIdle()
        rule.onNodeWithTag("lock-screen").assertIsDisplayed()
        assertTrue(rule.onAllNodes(hasTestTag("content")).fetchSemanticsNodes().isEmpty())
        auth.outcome = AuthOutcome.Success
        rule.onNodeWithTag("lock-unlock").performClick()
        rule.waitForIdle()
        rule.waitUntil(3_000) { !lock.state.value.locked }
        assertEquals(2, auth.calls)
    }

    @Test
    fun noScreenLockOffersTurnOffWithConfirm() {
        val auth = FakeDeviceAuth(AuthOutcome.NotAvailable, insecure = true)
        val kv = MemorySecureKv(mapOf(LOCK_ENABLED_KEY to "1"))
        val lock = lockWith(auth, kv)
        rule.setContent { OrreryTheme(darkTheme = true) { LockGate(lock) { Text("secret", Modifier.testTag("content")) } } }
        rule.waitUntil(3_000) { lock.state.value.last == AuthOutcome.NotAvailable }
        rule.onNodeWithTag("lock-open-security").assertIsDisplayed()
        rule.onNodeWithTag("lock-turn-off").performClick()
        rule.waitUntil(3_000) { rule.onAllNodes(hasTestTag("lock-turn-off-confirm")).fetchSemanticsNodes().isNotEmpty() }
        rule.onNodeWithTag("lock-turn-off-confirm").performClick()
        rule.waitUntil(3_000) { !lock.state.value.enabled }
        assertEquals("0", kv.data[LOCK_ENABLED_KEY])
        rule.onNodeWithTag("content").assertIsDisplayed()
    }

    @Test
    fun disabledLockShowsContentWithoutAsking() {
        val auth = FakeDeviceAuth()
        val lock = lockWith(auth, MemorySecureKv(mapOf(LOCK_ENABLED_KEY to "0")))
        rule.setContent { OrreryTheme(darkTheme = true) { LockGate(lock) { Text("secret", Modifier.testTag("content")) } } }
        rule.onNodeWithTag("content").assertIsDisplayed()
        assertEquals(0, auth.calls)
    }

    @Test
    fun controlsRouteSwitchAndTimeout() {
        val log = mutableListOf<String>()
        val actions = LockControlsActions({ log += "on$it" }, { log += it.key }, {}, {})
        rule.setContent { OrreryTheme(darkTheme = false) { LockControls(LockControlsState(true, LockTimeout.Hour1, false), actions) } }
        rule.onNodeWithTag("lock-switch").performClick()
        rule.onNodeWithTag("lock-timeout-0").performClick()
        assertEquals(listOf("onfalse", "everyOpen"), log)
    }
}

abstract class LockShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    private val noop = LockScreenActions({}, {}, {}, {}, {})

    protected fun screen(dark: Boolean, last: AuthOutcome?, name: String) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { LockScreen(LockScreenState(false, last, false, 0), noop) } }
        rule.mainClock.advanceTimeBy(600)
        rule.onRoot().captureRoboImage("src/test/screenshots/lock_${name}_${if (dark) "dark" else "light"}_$suffix.png")
    }

    protected fun controls(dark: Boolean) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            OrreryTheme(darkTheme = dark) {
                Column(Modifier.fillMaxSize().background(Orrery.colors.canvas).padding(16.dp)) {
                    LockControls(LockControlsState(true, LockTimeout.Minutes15, false, note = dev.ccm.orrery.remote.R.string.lock_cancelled), LockControlsActions({}, {}, {}, {}))
                }
            }
        }
        rule.mainClock.advanceTimeBy(600)
        rule.onRoot().captureRoboImage("src/test/screenshots/lock_settings_${if (dark) "dark" else "light"}_$suffix.png")
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class LockShotsEnTest : LockShots("en") {
    @Test fun screenDark() = screen(true, null, "screen")

    @Test fun screenLight() = screen(false, null, "screen")

    @Test fun missingDark() = screen(true, AuthOutcome.NotAvailable, "missing")

    @Test fun settingsLight() = controls(false)

    @Test fun settingsDark() = controls(true)
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h640dp-xxhdpi")
class LockShotsViTest : LockShots("vi") {
    @Test fun screenLight() = screen(false, null, "screen")

    @Test fun settingsLight() = controls(false)
}
