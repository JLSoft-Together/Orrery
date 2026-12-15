package dev.ccm.orrery.remote.feature.apkinstall

import dev.ccm.orrery.remote.feature.apkinstall.data.APK_CHUNK_BYTES
import dev.ccm.orrery.remote.feature.apkinstall.data.RelayApkSource
import dev.ccm.orrery.remote.feature.apkinstall.data.RelayCommandFailed
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkError
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkOffer
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkPhase
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkRoute
import dev.ccm.orrery.remote.feature.apkinstall.domain.isPrivateLanHost
import dev.ccm.orrery.remote.feature.apkinstall.engine.ApkInstallFlow
import dev.ccm.orrery.remote.feature.apkinstall.engine.ApkInstaller
import dev.ccm.orrery.remote.feature.apkinstall.engine.ApkRelay
import dev.ccm.orrery.remote.feature.apkinstall.engine.ApkResponse
import dev.ccm.orrery.remote.feature.apkinstall.engine.ApkSource
import dev.ccm.orrery.remote.feature.apkinstall.engine.InstallStart
import java.io.File
import java.nio.file.Files
import java.security.MessageDigest
import java.util.Base64
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

private fun sha(bytes: ByteArray) = MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }

private fun bodyOf(bytes: ByteArray, chunk: Int = 1000): ApkResponse = ApkResponse(200, bytes.size.toLong()) { sink ->
    var i = 0
    while (i < bytes.size) {
        val end = minOf(bytes.size, i + chunk)
        if (!sink(bytes.copyOfRange(i, end))) break
        i = end
    }
}

class FakeSource(private val responses: Map<String, () -> ApkResponse>) : ApkSource {
    val opened = mutableListOf<String>()
    override suspend fun open(url: String): ApkResponse {
        opened += url
        return responses[url]?.invoke() ?: throw java.io.IOException("unreachable")
    }

    override fun close() = Unit
}

class FakeInstaller(var allowed: Boolean = true, var result: InstallStart = InstallStart.Started, var free: Long? = null) : ApkInstaller {
    var installed: ByteArray? = null
    override fun canInstall() = allowed
    override fun openSettings() = Unit
    override fun freeBytes(dir: File): Long? = free
    override suspend fun install(file: File): InstallStart {
        installed = file.readBytes()
        return result
    }
}

class ApkInstallFlowTest {
    private val bytes = ByteArray(5_000) { (it % 251).toByte() }
    private val dir = Files.createTempDirectory("apk").toFile()
    private fun offer(urls: List<String> = listOf("http://192.168.1.5:8080/a.apk"), ticket: String? = null, sha256: String = sha(bytes)) =
        ApkOffer(urls, bytes.size.toLong(), sha256, exp = Long.MAX_VALUE / 2000, ticket = ticket)

    @Test
    fun offerParsesOnlyPrivateLanUrlsAndValidFields() {
        val raw = """{"size":10,"sha256":"${"a".repeat(64)}","exp":99,"url":"http://10.0.0.2:9/x","urls":["http://8.8.8.8:80/x","http://192.168.0.2/x","http://172.16.1.1:1/y","http://10.0.0.2:9/x"],"app":"Demo\u0007","notes":"n"}"""
        val o = ApkOffer.parse(raw, "m1")!!
        assertEquals(listOf("http://10.0.0.2:9/x", "http://172.16.1.1:1/y"), o.urls)
        assertEquals("Demo", o.app)
        assertEquals("m1", o.machine)
        assertNull(ApkOffer.parse("""{"size":10,"sha256":"bad","exp":99,"ticket":"abcdefghijklmnop"}"""))
        assertNull(ApkOffer.parse("""{"size":10,"sha256":"${"a".repeat(64)}","exp":99,"urls":["https://10.0.0.1:1/x"]}"""))
        assertEquals("abcdefghijklmnop", ApkOffer.parse("""{"size":10,"sha256":"${"a".repeat(64)}","exp":99,"ticket":"abcdefghijklmnop"}""")!!.ticket)
        assertTrue(isPrivateLanHost("172.31.0.1"))
        assertFalse(isPrivateLanHost("172.32.0.1"))
        assertFalse(isPrivateLanHost("192.168.01.1"))
    }

    @Test
    fun wifiDownloadVerifiesShaAndInstalls() = runBlocking {
        val installer = FakeInstaller()
        val o = offer()
        val flow = ApkInstallFlow(o, FakeSource(mapOf(o.urls[0] to { bodyOf(bytes) })), installer, dir)
        flow.start()
        assertEquals(ApkPhase.Started, flow.state.value.phase)
        assertEquals(ApkRoute.Wifi, flow.route.value)
        assertTrue(installer.installed!!.contentEquals(bytes))
    }

    @Test
    fun badShaDeletesFileAndFails() = runBlocking {
        val o = offer(sha256 = "0".repeat(64))
        val flow = ApkInstallFlow(o, FakeSource(mapOf(o.urls[0] to { bodyOf(bytes) })), FakeInstaller(), dir)
        flow.start()
        assertEquals(ApkError.Sha, flow.state.value.error)
        assertTrue(dir.listFiles().orEmpty().isEmpty())
    }

    @Test
    fun expiredStatusAndExpiredOfferAndLanOnly() = runBlocking {
        val o = offer()
        val gone = ApkInstallFlow(o, FakeSource(mapOf(o.urls[0] to { ApkResponse(410, null) { } })), FakeInstaller(), dir)
        gone.start()
        assertEquals(ApkError.Expired, gone.state.value.error)
        val old = ApkInstallFlow(o.copy(exp = 1), FakeSource(emptyMap()), FakeInstaller(), dir)
        old.start()
        assertEquals(ApkError.Expired, old.state.value.error)
        val lan = ApkInstallFlow(o, FakeSource(emptyMap()), FakeInstaller(), dir)
        lan.start()
        assertEquals(ApkError.Lan, lan.state.value.error)
    }

    @Test
    fun permissionSpaceAndSizeGuards() = runBlocking {
        val o = offer()
        val noPerm = ApkInstallFlow(o, FakeSource(emptyMap()), FakeInstaller(allowed = false), dir)
        noPerm.start()
        assertEquals(ApkPhase.NeedPermission, noPerm.state.value.phase)
        val noSpace = ApkInstallFlow(o, FakeSource(emptyMap()), FakeInstaller(free = 10), dir)
        noSpace.start()
        assertEquals(ApkError.Space, noSpace.state.value.error)
        val big = ApkInstallFlow(o, FakeSource(mapOf(o.urls[0] to { bodyOf(bytes + bytes).let { ApkResponse(200, null, it.body) } })), FakeInstaller(), dir)
        big.start()
        assertEquals(ApkError.Size, big.state.value.error)
    }

    @Test
    fun fallsBackToRelayChunksWhenLanIsUnreachable() = runBlocking {
        val big = ByteArray(APK_CHUNK_BYTES + 100) { (it % 7).toByte() }
        val calls = mutableListOf<Long>()
        val relay: ApkRelay = RelayApkSource(connect = { true }, chunk = { fields: JsonObject ->
            val at = fields["offset"]!!.jsonPrimitive.content.toLong()
            calls += at
            val end = minOf(big.size.toLong(), at + APK_CHUNK_BYTES).toInt()
            buildJsonObject {
                put("b64", JsonPrimitive(Base64.getEncoder().encodeToString(big.copyOfRange(at.toInt(), end))))
                put("offset", JsonPrimitive(at))
                put("total", JsonPrimitive(big.size))
                put("eof", JsonPrimitive(end == big.size))
            }
        })
        val o = ApkOffer(listOf("http://192.168.1.5:8080/a.apk"), big.size.toLong(), sha(big), Long.MAX_VALUE / 2000, ticket = "abcdefghijklmnop")
        val installer = FakeInstaller()
        val flow = ApkInstallFlow(o, FakeSource(emptyMap()), installer, dir, relay)
        flow.start()
        assertEquals(ApkPhase.Started, flow.state.value.phase)
        assertEquals(ApkRoute.Relay, flow.route.value)
        assertEquals(listOf(0L, APK_CHUNK_BYTES.toLong()), calls)
        assertTrue(installer.installed!!.contentEquals(big))
    }

    @Test
    fun relayErrorsMapToExpiredAndRelay() = runBlocking {
        val o = ApkOffer(emptyList(), bytes.size.toLong(), sha(bytes), Long.MAX_VALUE / 2000, ticket = "abcdefghijklmnop")
        val used = ApkInstallFlow(o, FakeSource(emptyMap()), FakeInstaller(), dir, RelayApkSource({ true }, { throw RelayCommandFailed("used") }))
        used.start()
        assertEquals(ApkError.Expired, used.state.value.error)
        val down = ApkInstallFlow(o, FakeSource(emptyMap()), FakeInstaller(), dir, RelayApkSource({ false }, { error("x") }))
        down.start()
        assertEquals(ApkError.Relay, down.state.value.error)
    }
}
