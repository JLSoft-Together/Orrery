package dev.ccm.orrery.remote.feature.migration.data

import android.content.Context
import dev.ccm.orrery.remote.feature.migration.domain.FlutterSecureFormat
import dev.ccm.orrery.remote.feature.migration.domain.LegacyMachine
import dev.ccm.orrery.remote.feature.migration.domain.LegacyMachines
import java.io.File

class LegacyMachinesFile(private val context: Context) {
    fun file(): File = File(context.filesDir, FlutterSecureFormat.MACHINES_FILE)

    fun read(): List<LegacyMachine> {
        val f = file()
        if (!f.isFile) return emptyList()
        return runCatching { LegacyMachines.parse(f.readText()) }.getOrDefault(emptyList())
    }
}
