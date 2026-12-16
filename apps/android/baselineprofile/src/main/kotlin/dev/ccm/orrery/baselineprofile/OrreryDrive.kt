package dev.ccm.orrery.baselineprofile

import androidx.benchmark.macro.MacrobenchmarkScope
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.uiautomator.By
import androidx.test.uiautomator.UiObject2

const val TARGET_PACKAGE = "dev.ccm.orrery.remote.benchmark"
private const val MAIN_ACTIVITY = "dev.ccm.orrery.remote.MainActivity"
private const val WAIT_MS = 8_000L
private const val SHORT_MS = 2_500L

object Labels {
    const val MACHINE = "Fake Desktop"
    const val PANE = "claude"
    const val LOCKED = "Orrery Remote đang khoá"
    const val LOCK_OFF = "Tắt khoá app"
    const val PAIR = "Ghép đôi"
    const val MORE = "Thêm"
    const val VIEW_TERMINAL = "Xem terminal"
    const val CHAT_HINT = "Nhắn Claude"
    const val TERMINAL_ESC = "Esc"
    const val TOOLS_ROOT = "demo"
    const val CHANGES = "Changes"
    const val CHANGED_FILE = "main.dart"
}

private fun pairingPayload(): String? = InstrumentationRegistry.getArguments().getString("orreryQr")

private fun MacrobenchmarkScope.find(label: String, timeout: Long): UiObject2? {
    val deadline = System.currentTimeMillis() + timeout
    do {
        val node = device.findObject(By.text(label)) ?: device.findObject(By.desc(label))
        if (node != null) return node
        Thread.sleep(150)
    } while (System.currentTimeMillis() < deadline)
    return null
}

private fun MacrobenchmarkScope.shown(label: String, timeout: Long = WAIT_MS): Boolean = find(label, timeout) != null

private fun MacrobenchmarkScope.tap(label: String, timeout: Long = WAIT_MS): Boolean {
    val node = find(label, timeout) ?: return false
    node.click()
    return true
}

fun MacrobenchmarkScope.ensureReady() {
    killProcess()
    startActivityAndWait()
    if (shown(Labels.LOCKED, SHORT_MS)) {
        tap(Labels.LOCK_OFF)
        device.waitForIdle()
        tap(Labels.LOCK_OFF)
        device.waitForIdle()
    }
    if (shown(Labels.MACHINE, SHORT_MS)) return
    val qr = pairingPayload() ?: error("orreryQr instrumentation argument missing")
    device.executeShellCommand("am start -n $TARGET_PACKAGE/$MAIN_ACTIVITY -e pairQr $qr")
    check(tap(Labels.PAIR)) { "pair sheet did not show" }
    check(shown(Labels.MACHINE, 15_000)) { "machine card did not show after pairing" }
}

fun MacrobenchmarkScope.openMachineHome() {
    check(tap(Labels.MACHINE)) { "machine card missing" }
    check(shown(Labels.PANE)) { "pane card missing" }
}

fun MacrobenchmarkScope.openChat() {
    check(tap(Labels.PANE)) { "pane card missing" }
    check(shown(Labels.CHAT_HINT, 15_000)) { "chat did not open" }
}

fun MacrobenchmarkScope.openTerminalFromChat() {
    check(tap(Labels.MORE)) { "more button missing" }
    check(tap(Labels.VIEW_TERMINAL)) { "terminal entry missing" }
    check(shown(Labels.TERMINAL_ESC, 15_000)) { "terminal did not open" }
}

fun MacrobenchmarkScope.openDiffFromMachineHome() {
    val width = device.displayWidth
    device.click(width * 4 / 5, 160)
    check(tap(Labels.TOOLS_ROOT)) { "tools root missing" }
    check(tap(Labels.CHANGES)) { "changes tool missing" }
    check(tap(Labels.CHANGED_FILE)) { "changed file missing" }
    device.waitForIdle()
    Thread.sleep(1_500)
}

fun MacrobenchmarkScope.flingDown(times: Int = 4) {
    val x = device.displayWidth / 2
    val h = device.displayHeight
    repeat(times) {
        device.swipe(x, h * 3 / 5, x, h * 2 / 5, 12)
        device.waitForIdle()
    }
}

fun MacrobenchmarkScope.flingUp(times: Int = 4) {
    val x = device.displayWidth / 2
    val h = device.displayHeight
    repeat(times) {
        device.swipe(x, h * 2 / 5, x, h * 3 / 5, 12)
        device.waitForIdle()
    }
}
