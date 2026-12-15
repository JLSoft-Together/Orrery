package dev.ccm.orrery.remote.feature.migration.data

import android.content.Context
import dev.ccm.orrery.remote.feature.migration.domain.FlutterSecureFormat
import dev.ccm.orrery.remote.feature.migration.domain.LegacyMachine
import dev.ccm.orrery.remote.feature.migration.domain.LegacyMachines
import dev.ccm.orrery.remote.feature.migration.domain.LegacyMachinesSource
import java.io.File

class LegacyMachinesFile(private val context: Context) : LegacyMachinesSource {
    fun file(): File = File(context.filesDir, FlutterSecureFormat.MACHINES_FILE)

    override fun read(): List<LegacyMachine> {
        val f = file()
        if (!f.isFile) return emptyList()
        return runCatching { LegacyMachines.parse(f.readText()) }.getOrDefault(emptyList())
    }
}
