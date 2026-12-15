package dev.ccm.orrery.remote.feature.migration.domain

import java.util.Base64
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class FlutterSecureFormatTest {
    @Test
    fun userKeyStripsThePluginPrefixOnly() {
        assertEquals("remote.static_key", FlutterSecureFormat.userKey("${FlutterSecureFormat.KEY_PREFIX}_remote.static_key"))
        assertNull(FlutterSecureFormat.userKey("FlutterSecureSAlgorithmKey"))
        assertNull(FlutterSecureFormat.userKey(FlutterSecureFormat.WRAPPED_KEY))
    }

    @Test
    fun rsaAliasMatchesThePluginAlias() {
        assertEquals("dev.ccm.orrery.remote.FlutterSecureStoragePluginKeyOAEP", FlutterSecureFormat.rsaAlias("dev.ccm.orrery.remote"))
    }

    @Test
    fun cipherSupportAcceptsDefaultsAndMissingMarkers() {
        assertEquals(CipherSupport.Supported, FlutterSecureFormat.cipherSupport(null, null))
        assertEquals(CipherSupport.Supported, FlutterSecureFormat.cipherSupport(FlutterSecureFormat.RSA_OAEP, FlutterSecureFormat.AES_GCM))
        assertTrue(FlutterSecureFormat.cipherSupport("RSA_ECB_PKCS1Padding", "AES_CBC_PKCS7Padding") is CipherSupport.Unsupported)
        assertTrue(FlutterSecureFormat.cipherSupport("AES_GCM_NoPadding", FlutterSecureFormat.AES_GCM) is CipherSupport.Unsupported)
    }

    @Test
    fun decodeStoredAcceptsAndroidDefaultBase64WithLineBreaks() {
        val raw = ByteArray(80) { it.toByte() }
        val wrapped = Base64.getMimeEncoder(76, "\n".toByteArray()).encodeToString(raw) + "\n"
        assertArrayEquals(raw, FlutterSecureFormat.decodeStored(wrapped))
    }

    @Test
    fun splitIvTakesTwelveBytes() {
        val data = ByteArray(30) { it.toByte() }
        val (iv, payload) = FlutterSecureFormat.splitIv(data)!!
        assertEquals(12, iv.size)
        assertEquals(18, payload.size)
        assertNull(FlutterSecureFormat.splitIv(ByteArray(12)))
    }

    @Test
    fun decodeUrlKeyHandlesPaddedAndUnpadded() {
        val raw = ByteArray(32) { (it * 7).toByte() }
        val padded = Base64.getUrlEncoder().encodeToString(raw)
        assertArrayEquals(raw, FlutterSecureFormat.decodeUrlKey(padded))
        assertArrayEquals(raw, FlutterSecureFormat.decodeUrlKey(padded.trimEnd('=')))
        assertNull(FlutterSecureFormat.decodeUrlKey("***"))
    }
}
