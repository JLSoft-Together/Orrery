package dev.ccm.orrery.remote.feature.migration

import android.util.Log
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import dev.ccm.orrery.remote.App
import dev.ccm.orrery.remote.feature.migration.data.PrefsTombstoneStore
import dev.ccm.orrery.remote.feature.migration.domain.FlutterSecureFormat
import dev.ccm.orrery.remote.feature.migration.domain.LegacyMachines
import dev.ccm.orrery.remote.feature.migration.domain.Tombstone
import java.io.File
import java.security.KeyStore
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class MigrationDeviceTest {
    @Test
    fun launchMigratesTheFlutterStoreOnce() = runBlocking {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val graph = (context.applicationContext as App).graph
        withTimeout(15_000) { graph.awaitReady() }
        val stone = PrefsTombstoneStore(context).read()
        assertNotNull(stone)
        Log.i("OrreryMigration", "package=${context.packageName} state=${stone!!.state} count=${stone.count} kept=${stone.kept} attempts=${stone.attempts} repair=${stone.repair}")
        assertTrue(stone.finished)
        val expect = InstrumentationRegistry.getArguments().getString("expectLegacy") == "true"
        if (expect) {
            assertEquals(Tombstone.DONE, stone.state)
            assertNotNull(graph.secureKv.read(LegacyMachines.STATIC_KEY))
            assertNotNull(graph.secureKv.read(LegacyMachines.DEVICE_ID))
            val prefsDir = File(context.applicationInfo.dataDir, "shared_prefs")
            for (name in listOf(FlutterSecureFormat.DATA_PREFS, FlutterSecureFormat.KEY_PREFS, FlutterSecureFormat.CONFIG_PREFS)) {
                assertFalse(name, File(prefsDir, "$name.xml").exists())
            }
            val keys = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
            assertFalse(keys.containsAlias(FlutterSecureFormat.rsaAlias(context.packageName)))
            assertTrue(graph.machines.load().isNotEmpty())
            val identity = graph.keyStore.load()
            assertEquals(32, identity.privateKey.size)
            assertNotNull(graph.ffi.publicKeyOf(identity.privateKey))
        }
    }
}
