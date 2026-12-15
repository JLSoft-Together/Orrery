package dev.ccm.orrery.remote.feature.home.domain

import dev.ccm.orrery.remote.remote.machines.Machine
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.util.Locale
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

private fun formatter(pattern: String, zone: ZoneId): DateTimeFormatter =
    DateTimeFormatter.ofPattern(pattern, Locale.ROOT).withZone(zone)

fun pairedDateText(pairedAtSeconds: Long, zone: ZoneId = ZoneId.systemDefault()): String =
    formatter("dd/MM/yyyy", zone).format(Instant.ofEpochSecond(pairedAtSeconds))

fun pairedDayText(pairedAtSeconds: Long, zone: ZoneId = ZoneId.systemDefault()): String =
    formatter("dd/MM", zone).format(Instant.ofEpochSecond(pairedAtSeconds))

fun clockText(epochMillis: Long, zone: ZoneId = ZoneId.systemDefault()): String =
    formatter("HH:mm", zone).format(Instant.ofEpochMilli(epochMillis))

fun osOfHello(hello: JsonObject?): String? {
    for (key in listOf("os", "platform")) {
        val value = hello?.get(key) as? JsonPrimitive ?: continue
        if (!value.isString) continue
        val text = value.content.trim()
        if (text.isNotEmpty()) return text
    }
    return null
}

fun machineLabels(
    machines: List<Machine>,
    zone: ZoneId = ZoneId.systemDefault(),
    osOf: (String) -> String? = { null },
): Map<String, String> {
    val byName = LinkedHashMap<String, MutableList<Machine>>()
    machines.forEach { byName.getOrPut(it.displayName) { mutableListOf() }.add(it) }
    val out = LinkedHashMap<String, String>()
    for ((name, group) in byName) {
        if (group.size == 1) {
            out[group.first().id] = name
            continue
        }
        val osCount = HashMap<String, Int>()
        group.forEach { m -> osOf(m.id)?.let { osCount[it] = (osCount[it] ?: 0) + 1 } }
        for (m in group) {
            val os = osOf(m.id)
            val suffix = if (os != null && osCount[os] == 1) os else pairedDateText(m.pairedAt, zone)
            out[m.id] = "$name ($suffix)"
        }
    }
    return out
}
