package dev.ccm.orrery.remote.feature.testdev

import dev.ccm.orrery.remote.feature.testdev.domain.MAX_SHOT_BYTES
import dev.ccm.orrery.remote.feature.testdev.domain.TestAction
import dev.ccm.orrery.remote.feature.testdev.domain.TestApp
import dev.ccm.orrery.remote.feature.testdev.domain.TestDevFailure
import dev.ccm.orrery.remote.feature.testdev.domain.TestDevReply
import dev.ccm.orrery.remote.feature.testdev.domain.TestDevView
import dev.ccm.orrery.remote.feature.testdev.domain.TestDevice
import dev.ccm.orrery.remote.feature.testdev.domain.TestError
import dev.ccm.orrery.remote.feature.testdev.domain.TestShot
import dev.ccm.orrery.remote.feature.testdev.domain.actionEnabled
import dev.ccm.orrery.remote.feature.testdev.domain.actionFields
import dev.ccm.orrery.remote.feature.testdev.domain.parseTestDevReply
import dev.ccm.orrery.remote.feature.testdev.domain.testErrorOf
import kotlin.io.encoding.Base64
import kotlin.io.encoding.ExperimentalEncodingApi
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

@OptIn(ExperimentalEncodingApi::class)
class TestDevModelTest {
    private val ready = TestDevice("d1", "Pixel", "device", ready = true, emulator = false)
    private val offline = TestDevice("d2", "Old", "offline", ready = false, emulator = false)
    private val installable = TestApp("s1", "dev.app", "Alpha", "debug", install = true, cwd = "")
    private val noApk = TestApp("s2", "dev.other", "", "", install = false, cwd = "")

    @Test
    fun viewParsesDevicesAppsAndDefaultsToTheInstallableBuild() {
        val view = (devicesReply() as TestDevReply.Done).data.let { TestDevView.parse(it) }
        assertTrue(view.adb)
        assertTrue(view.full)
        assertEquals(listOf("d1", "d2"), view.devices.map { it.id })
        assertEquals(listOf(true, false), view.devices.map { it.ready })
        assertEquals(true, view.devices[1].emulator)
        assertEquals("s1", view.defaultApp?.session)
        assertEquals("s2", view.appFor("s2")?.session)
        assertEquals("s1", view.appFor("missing")?.session)
        assertEquals("Alpha, dev.app (debug)", view.apps[0].label)
        assertEquals("dev.other", view.apps[1].label)
        assertEquals(TestDevView.Empty, TestDevView.parse(JsonPrimitive("x")))
    }

    @Test
    fun actionEnabledNeedsFullReadyDeviceIdleAndAnApkForInstalls() {
        assertTrue(actionEnabled(TestAction.Shot, true, ready, null, false))
        assertFalse(actionEnabled(TestAction.Shot, false, ready, installable, false))
        assertFalse(actionEnabled(TestAction.Shot, true, offline, installable, false))
        assertFalse(actionEnabled(TestAction.Shot, true, ready, installable, true))
        assertFalse(actionEnabled(TestAction.Launch, true, ready, null, false))
        assertTrue(actionEnabled(TestAction.Launch, true, ready, noApk, false))
        assertFalse(actionEnabled(TestAction.Install, true, ready, noApk, false))
        assertTrue(actionEnabled(TestAction.Install, true, ready, installable, false))
        assertFalse(actionEnabled(TestAction.Reinstall, true, ready, noApk, false))
        assertTrue(actionEnabled(TestAction.Clear, true, ready, noApk, false))
    }

    @Test
    fun fiveActionsOnlyWipeAndReinstallAreDangerous() {
        assertEquals(5, TestAction.entries.size)
        assertEquals(listOf(TestAction.Clear, TestAction.Reinstall), TestAction.entries.filter { it.dangerous })
        assertEquals(listOf("install", "launch", "shot", "clear", "reinstall"), TestAction.entries.map { it.wire })
    }

    @Test
    fun fieldsForShotCarryOnlyTheDeviceOthersAlsoActionAndSession() {
        val shot = actionFields(TestAction.Shot, ready, installable)
        assertEquals(setOf("device"), shot.keys)
        val act = actionFields(TestAction.Clear, ready, installable)
        assertEquals("clear", (act["action"] as JsonPrimitive).content)
        assertEquals("s1", (act["session"] as JsonPrimitive).content)
        assertEquals("null", actionFields(TestAction.Launch, ready, null)["session"].toString())
    }

    @Test
    fun shotAcceptsAJpegUnderTheCapAndRejectsEverythingElse() {
        val good = TestShot.parse(buildJsonObject { put("jpeg", Base64.encode(fakeJpeg())); put("w", 10); put("h", 20) }, 5)
        assertNotNull(good)
        assertEquals(5L, good!!.atMillis)
        assertEquals(64, good.bytes.size)
        fun bad(block: kotlinx.serialization.json.JsonObjectBuilder.() -> Unit) = assertNull(TestShot.parse(buildJsonObject(block), 0))
        bad { put("jpeg", Base64.encode(ByteArray(64) { 1 })); put("w", 1); put("h", 1) }
        bad { put("jpeg", Base64.encode(fakeJpeg())); put("w", 0); put("h", 1) }
        bad { put("jpeg", "***not base64***"); put("w", 1); put("h", 1) }
        bad { put("jpeg", Base64.encode(fakeJpeg(MAX_SHOT_BYTES + 10))); put("w", 1); put("h", 1) }
        bad { put("w", 1); put("h", 1) }
        assertNull(TestShot.parse(null, 0))
    }

    @Test
    fun errorCodesMapToTheTestErrors() {
        assertEquals(TestError.NotConnected, testErrorOf("offline"))
        assertEquals(TestError.NotConnected, testErrorOf("not-connected"))
        assertEquals(TestError.Signature, testErrorOf("signature"))
        assertEquals(TestError.Downgrade, testErrorOf("downgrade"))
        assertEquals(TestError.Adb, testErrorOf("adb-missing"))
        assertEquals(TestError.Other, testErrorOf("whatever"))
    }

    @Test
    fun replyParsingTellsDoneFromPendingCancelledAndFailure() {
        assertTrue(parseTestDevReply(buildJsonObject { put("data", buildJsonObject { put("x", 1) }) }) is TestDevReply.Done)
        assertEquals(TestDevReply.Pending, parseTestDevReply(buildJsonObject { put("confirm", "c1") }))
        assertEquals(TestDevReply.Cancelled, parseTestDevReply(buildJsonObject { put("cancelled", true) }))
        try {
            parseTestDevReply(buildJsonObject { put("data", buildJsonObject { put("ok", false); put("error", "signature"); put("detail", "d") }) })
            fail()
        } catch (error: TestDevFailure) {
            assertEquals("signature", error.code)
            assertEquals("d", error.detail)
        }
        try {
            parseTestDevReply(buildJsonObject { })
            fail()
        } catch (error: TestDevFailure) {
            assertEquals("denied", error.code)
        }
    }
}
