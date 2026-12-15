package dev.ccm.orrery.remote.feature.migration

import android.util.Log
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import dev.ccm.orrery.remote.feature.migration.di.MigrationModule
import dev.ccm.orrery.remote.feature.migration.domain.MigrationVerdict
import dev.ccm.orrery.remote.remote.ffi.RemoteFfi
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class LegacyStoreDeviceTest {
    @Test
    fun readsTheFlutterSecureStoreOfTheSameApp() {
        val target = InstrumentationRegistry.getInstrumentation().targetContext
        val report = runBlocking { MigrationModule(target, RemoteFfi(), Dispatchers.IO).inspect() }
        Log.i("OrreryMigration", "package=${target.packageName} $report")
        val expect = InstrumentationRegistry.getArguments().getString("expectLegacy") == "true"
        if (expect) {
            assertEquals(MigrationVerdict.Migratable, report.verdict)
            assertTrue(report.staticKeyValid)
            assertTrue(report.liveMachines > 0)
        }
    }
}
