package dev.ccm.orrery.baselineprofile

import androidx.benchmark.macro.junit4.BaselineProfileRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class BaselineProfileGenerator {
    @get:Rule
    val rule = BaselineProfileRule()

    @Test
    fun generate() = rule.collect(packageName = TARGET_PACKAGE) {
        pressHome()
        ensureReady()
        openMachineHome()
        openChat()
        flingUp(3)
        flingDown(3)
        openTerminalFromChat()
        flingDown(3)
        flingUp(3)
        device.pressBack()
        device.pressBack()
        device.waitForIdle()
        openMachineHome()
        openDiffFromMachineHome()
        flingDown(4)
        flingUp(2)
        device.pressBack()
        device.waitForIdle()
    }
}
