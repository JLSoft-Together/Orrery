package dev.ccm.orrery.remote.core.secret

import java.util.Base64
import javax.crypto.KeyGenerator
import kotlinx.coroutines.async
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SecretStoreTest {
    private val key = KeyGenerator.getInstance("AES").apply { init(256) }.generateKey()
    private val blobs = MemorySecretBlobs()

    private fun store(dispatcher: kotlinx.coroutines.CoroutineDispatcher) = SecretStore(AesGcmSecretCipher { key }, blobs, dispatcher)

    @Test
    fun roundTripsAndNeverStoresPlainText() = runTest {
        val kv = store(StandardTestDispatcher(testScheduler))
        kv.write("remote.static_key", "secret-value-ü")
        assertEquals("secret-value-ü", kv.read("remote.static_key"))
        val raw = blobs.data.getValue("remote.static_key")
        assertFalse(raw.contains("secret"))
        val bytes = Base64.getDecoder().decode(raw)
        assertTrue(bytes.size > AesGcmSecretCipher.IV_LEN + AesGcmSecretCipher.TAG_BYTES)
    }

    @Test
    fun usesAFreshIvForEveryWrite() = runTest {
        val kv = store(StandardTestDispatcher(testScheduler))
        kv.write("a", "same")
        val first = blobs.data.getValue("a")
        kv.write("a", "same")
        val second = blobs.data.getValue("a")
        assertNotEquals(first, second)
        val iv1 = Base64.getDecoder().decode(first).copyOfRange(0, 12)
        val iv2 = Base64.getDecoder().decode(second).copyOfRange(0, 12)
        assertFalse(iv1.contentEquals(iv2))
    }

    @Test
    fun valueMovedToAnotherKeyDoesNotDecrypt() = runTest {
        val kv = store(StandardTestDispatcher(testScheduler))
        kv.write("remote.relay_token.a", "token-a")
        blobs.data["remote.relay_token.b"] = blobs.data.getValue("remote.relay_token.a")
        assertNull(kv.read("remote.relay_token.b"))
        assertEquals("token-a", kv.read("remote.relay_token.a"))
    }

    @Test
    fun tamperedOrForeignValuesReadAsNull() = runTest {
        val kv = store(StandardTestDispatcher(testScheduler))
        kv.write("k", "v")
        val bytes = Base64.getDecoder().decode(blobs.data.getValue("k"))
        bytes[bytes.size - 1] = (bytes[bytes.size - 1].toInt() xor 1).toByte()
        blobs.data["k"] = Base64.getEncoder().encodeToString(bytes)
        assertNull(kv.read("k"))
        blobs.data["k"] = "not base64 !!"
        assertNull(kv.read("k"))
        val other = SecretStore(AesGcmSecretCipher { KeyGenerator.getInstance("AES").apply { init(256) }.generateKey() }, blobs, StandardTestDispatcher(testScheduler))
        other.write("x", "y")
        assertNull(kv.read("x"))
    }

    @Test
    fun deleteRemovesTheEntry() = runTest {
        val kv = store(StandardTestDispatcher(testScheduler))
        kv.write("k", "v")
        kv.delete("k")
        assertNull(kv.read("k"))
        assertTrue(blobs.data.isEmpty())
    }

    @Test
    fun gatedKvWaitsForTheGate() = runTest {
        val gate = ReadyGate()
        val inner = MemorySecureKv(mapOf("k" to "v"))
        val kv = GatedSecureKv(inner) { gate.await() }
        val read = async { kv.read("k") }
        runCurrent()
        assertFalse(read.isCompleted)
        gate.open()
        assertEquals("v", read.await())
        assertTrue(gate.isOpen)
    }

    @Test
    fun masksRelayTokenKeys() {
        assertEquals("remote.relay_token.*", maskSecretKey("remote.relay_token.m1"))
        assertEquals("remote.static_key", maskSecretKey("remote.static_key"))
    }
}
