package dev.ccm.orrery.remote.remote.machines

import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import java.nio.ByteBuffer
import java.nio.file.Files
import java.util.Base64
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class MachinesTest {
    private fun tokenText(exp: Long): String {
        val bytes = ByteArray(16 + 8 + 32)
        ByteBuffer.wrap(bytes, 16, 8).putLong(exp)
        return Base64.getUrlEncoder().encodeToString(bytes).replace("=", "")
    }

    private fun machine(id: String, name: String, revoked: Boolean = false) =
        Machine(id = id, name = name, mkey = ByteArray(32) { 7 }, pairedAt = 1, revoked = revoked)

    @Test
    fun relayTokenReadsExpiry() {
        assertEquals(1234567890L, RelayToken.parse(tokenText(1234567890))!!.exp)
        assertEquals(4300000000L, RelayToken.parse(tokenText(4300000000))!!.exp)
        assertNull(RelayToken.parse("!!!"))
        assertNull(RelayToken.parse("abcd"))
        assertTrue(RelayToken.parse(tokenText(100))!!.expired(100))
        assertFalse(RelayToken.parse(tokenText(100))!!.expired(99))
    }

    @Test
    fun aliasIsCleaned() {
        assertEquals(40, cleanAlias("📱".repeat(60))!!.codePointCount(0, cleanAlias("📱".repeat(60))!!.length))
        assertEquals("abc", cleanAlias("a\u0007b​‮c"))
        assertNull(cleanAlias("\n \t"))
        assertNull(cleanAlias(null))
    }

    @Test
    fun deviceNameFollowsFlutter() {
        assertEquals("Samsung SM-A217F", friendlyDeviceName("Android phone", "samsung", "SM-A217F"))
        assertEquals("Google Pixel 8", friendlyDeviceName("x", "Google", "Google Pixel 8"))
        assertTrue(friendlyDeviceName("x", "Acme", "M".repeat(80)).length <= MAX_DEVICE_NAME)
        assertEquals("Android phone", friendlyDeviceName("Android phone", null, " "))
    }

    @Test
    fun launchMachinePicksLikeFlutter() {
        val a = machine("a", "A")
        val b = machine("b", "B")
        val r = machine("r", "Old r", revoked = true)
        assertNull(launchMachineId(emptyList(), "a"))
        assertEquals("b", launchMachineId(listOf(a, b), "b"))
        assertEquals("a", launchMachineId(listOf(a, r), null))
        assertNull(launchMachineId(listOf(a, b), "gone"))
        assertNull(launchMachineId(listOf(a, b, r), "r"))
        assertEquals("a", launchMachineId(listOf(a, r), "r"))
        assertNull(launchMachineId(listOf(a), null) { false })
    }

    @Test
    fun repositoryRoundTripsFlutterFormat() = runTest {
        val dir = Files.createTempDirectory("machines").toFile()
        val kv = MemorySecureKv()
        val repo = MachineRepository(dir, kv)
        val token = RelayToken.parse(tokenText(4200000000))!!
        repo.save(machine("m1", "Studio").copy(lastHost = "10.0.0.2", lastPort = 4320, relayUrl = "https://r/", relayToken = token))
        repo.rename("m1", "  Desk ​ ")
        repo.save(machine("m1", "Studio 2"))
        assertEquals(token.token, kv.read(MachineRepository.tokenKey("m1")))
        val again = MachineRepository(dir, kv).load()
        assertEquals(1, again.size)
        assertEquals("Desk", again[0].alias)
        assertEquals("Studio 2", again[0].name)
        assertEquals(4200000000L, again[0].relayToken!!.exp)
        val flutterJson = """[{"id":"m9","name":"Old","mkey":"${Base64.getUrlEncoder().encodeToString(ByteArray(32))}","pairedAt":1.7E12,"lastHost":null,"lastPort":4320,"relayUrl":null,"revoked":true,"extra":1}]"""
        val dir2 = Files.createTempDirectory("machines").toFile()
        java.io.File(dir2, MachineRepository.FILE_NAME).writeText(flutterJson)
        val legacy = MachineRepository(dir2, MemorySecureKv()).load().single()
        assertTrue(legacy.revoked)
        assertEquals(1_700_000_000_000L, legacy.pairedAt)
        repo.remove("m1")
        assertNull(kv.read(MachineRepository.tokenKey("m1")))
        assertTrue(MachineRepository(dir, kv).load().isEmpty())
    }
}
