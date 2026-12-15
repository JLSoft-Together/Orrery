package dev.ccm.orrery.remote.remote.role

import dev.ccm.orrery.remote.remote.store.StoreHarness
import dev.ccm.orrery.remote.remote.store.j
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class DeviceRoleTest {
    @Test
    fun missingIsFullUnknownIsView() {
        assertEquals(DeviceRole.Full, parseDeviceRole(null))
        assertEquals(DeviceRole.Full, parseDeviceRole(JsonNull))
        assertEquals(DeviceRole.Full, parseDeviceRole(JsonPrimitive("full")))
        assertEquals(DeviceRole.Chat, parseDeviceRole(JsonPrimitive("chat")))
        assertEquals(DeviceRole.View, parseDeviceRole(JsonPrimitive("view")))
        assertEquals(DeviceRole.View, parseDeviceRole(JsonPrimitive("admin")))
        assertEquals(DeviceRole.View, parseDeviceRole(JsonPrimitive(3)))
        assertEquals(DeviceRole.Full, roleOfHello(null))
        assertEquals(DeviceRole.Full, roleOfHello(j("""{"caps":[]}""")))
        assertEquals(DeviceRole.Chat, roleOfHello(j("""{"role":"chat"}""")))
    }

    @Test
    fun canChatAndCanFull() {
        assertFalse(DeviceRole.View.canChat)
        assertTrue(DeviceRole.Chat.canChat)
        assertFalse(DeviceRole.Chat.canFull)
        assertTrue(DeviceRole.Full.canFull)
    }

    @Test
    fun shellTextNeedsFullOtherTextNeedsChat() {
        assertTrue(isShellText("!ls"))
        assertTrue(isShellText("  !ls"))
        assertFalse(isShellText("hello !"))
        assertFalse(canSendText(DeviceRole.Chat, "!ls"))
        assertTrue(canSendText(DeviceRole.Chat, "hi"))
        assertFalse(canSendText(DeviceRole.View, "hi"))
        assertTrue(canSendText(DeviceRole.Full, "!ls"))
        assertTrue(isRoleDenied("role"))
        assertFalse(isRoleDenied(null))
    }

    @Test
    fun storeUpdatesRoleFromDeviceRoleAndKeepsHello() = runTest {
        val h = StoreHarness(backgroundScope)
        assertEquals(DeviceRole.Full, h.s.role.value)
        h.s.handleEvent(j("""{"t":"hello","caps":["chat"],"role":"full"}"""))
        assertEquals(DeviceRole.Full, h.s.role.value)
        h.s.handleEvent(j("""{"t":"device.role","role":"chat"}"""))
        assertEquals(DeviceRole.Chat, h.s.role.value)
        assertEquals(DeviceRole.Chat, h.v.role)
        assertEquals(JsonArray(listOf(JsonPrimitive("chat"))), h.v.hello!!["caps"])
        h.s.handleEvent(j("""{"t":"device.role","role":5}"""))
        assertEquals(DeviceRole.Chat, h.s.role.value)
    }
}
