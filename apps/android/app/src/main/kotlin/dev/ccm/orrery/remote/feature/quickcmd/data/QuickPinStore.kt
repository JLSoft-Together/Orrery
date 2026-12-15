package dev.ccm.orrery.remote.feature.quickcmd.data

import dev.ccm.orrery.remote.core.prefs.AppPrefs
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

interface QuickPinStore {
    fun observe(machineId: String): Flow<Set<String>>

    fun write(machineId: String, pins: Set<String>)
}

class AppPrefsQuickPins(private val prefs: AppPrefs, private val scope: CoroutineScope) : QuickPinStore {
    override fun observe(machineId: String): Flow<Set<String>> = prefs.quickPins(machineId).map(::decodePins)

    override fun write(machineId: String, pins: Set<String>) {
        scope.launch { prefs.setQuickPins(machineId, encodePins(pins)) }
    }
}

fun encodePins(pins: Set<String>): String? = pins.filter { it.isNotEmpty() && '\n' !in it }.joinToString("\n").ifEmpty { null }

fun decodePins(raw: String?): Set<String> = raw?.split('\n')?.filter { it.isNotEmpty() }?.toCollection(LinkedHashSet()) ?: emptySet()
