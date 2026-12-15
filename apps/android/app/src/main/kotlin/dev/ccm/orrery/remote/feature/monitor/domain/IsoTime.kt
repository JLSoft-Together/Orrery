package dev.ccm.orrery.remote.feature.monitor.domain

import java.time.Instant
import java.time.LocalDateTime
import java.time.OffsetDateTime
import java.time.ZoneId
import java.time.format.DateTimeFormatter

fun parseIsoMillis(raw: String?, zone: ZoneId = ZoneId.systemDefault()): Long? {
    if (raw.isNullOrEmpty()) return null
    val text = raw.trim()
    return try {
        Instant.parse(text).toEpochMilli()
    } catch (_: Exception) {
        try {
            OffsetDateTime.parse(text).toInstant().toEpochMilli()
        } catch (_: Exception) {
            try {
                LocalDateTime.parse(text, DateTimeFormatter.ISO_LOCAL_DATE_TIME).atZone(zone).toInstant().toEpochMilli()
            } catch (_: Exception) {
                null
            }
        }
    }
}
