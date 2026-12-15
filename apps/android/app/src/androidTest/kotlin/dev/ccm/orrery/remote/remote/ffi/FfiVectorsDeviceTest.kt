package dev.ccm.orrery.remote.remote.ffi

import android.util.Log
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class FfiVectorsDeviceTest {
    private fun asset(name: String): String =
        InstrumentationRegistry.getInstrumentation().context.assets.open(name).bufferedReader().use { it.readText() }

    @Test
    fun kotlinBindingMatchesRustVectorsOnDevice() {
        val started = System.nanoTime()
        val failures = FfiVectorSuite(asset("vectors.json"), asset("push_seal_v2.json")).runAll()
        Log.i("OrreryFfi", "vectors failures=$failures took=${(System.nanoTime() - started) / 1_000_000}ms abi=${android.os.Build.SUPPORTED_ABIS.first()}")
        assertEquals(emptyList<String>(), failures)
    }
}
