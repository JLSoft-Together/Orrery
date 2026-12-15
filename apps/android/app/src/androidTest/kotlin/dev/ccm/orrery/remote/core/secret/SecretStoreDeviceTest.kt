package dev.ccm.orrery.remote.core.secret

import android.content.Context
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.security.KeyStore
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class SecretStoreDeviceTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val alias = "dev.ccm.orrery.remote.secret.test"
    private val file = "orrery_secret_test"

    private fun store(): SecretStore = SecretStore(
        AesGcmSecretCipher(KeystoreSecretKey(alias)::get),
        PrefsSecretBlobs { context.getSharedPreferences(file, Context.MODE_PRIVATE) },
        Dispatchers.IO,
    )

    @After
    fun cleanUp() {
        context.deleteSharedPreferences(file)
        KeyStore.getInstance("AndroidKeyStore").apply { load(null) }.deleteEntry(alias)
    }

    @Test
    fun roundTripsThroughTheAndroidKeystore() = runBlocking {
        val kv = store()
        kv.write("remote.static_key", "value-ü")
        assertEquals("value-ü", kv.read("remote.static_key"))
        assertEquals("value-ü", store().read("remote.static_key"))
        val raw = context.getSharedPreferences(file, Context.MODE_PRIVATE).getString("remote.static_key", null)!!
        assertFalse(raw.contains("value"))
        kv.delete("remote.static_key")
        assertNull(kv.read("remote.static_key"))
        val keys = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        assertTrue(keys.containsAlias(alias))
    }
}
