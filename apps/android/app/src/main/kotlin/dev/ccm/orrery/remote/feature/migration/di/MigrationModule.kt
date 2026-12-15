package dev.ccm.orrery.remote.feature.migration.di

import android.content.Context
import dev.ccm.orrery.remote.feature.migration.data.FlutterSecureStoreReader
import dev.ccm.orrery.remote.feature.migration.data.LegacyMachinesFile
import dev.ccm.orrery.remote.feature.migration.domain.MigrationPlanner
import dev.ccm.orrery.remote.feature.migration.domain.MigrationReport
import dev.ccm.orrery.remote.remote.ffi.RemoteFfi
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.withContext

class MigrationModule(context: Context, private val ffi: RemoteFfi, private val io: CoroutineDispatcher) {
    private val reader = FlutterSecureStoreReader(context)
    private val machines = LegacyMachinesFile(context)

    suspend fun inspect(): MigrationReport = withContext(io) {
        val started = System.nanoTime()
        val read = reader.read()
        val list = machines.read()
        val took = (System.nanoTime() - started) / 1_000_000
        MigrationPlanner.report(read, list, took, ffi::publicKeyOf)
    }
}
