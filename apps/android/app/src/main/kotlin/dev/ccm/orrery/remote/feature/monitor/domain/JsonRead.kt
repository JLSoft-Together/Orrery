package dev.ccm.orrery.remote.feature.monitor.domain

import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asNumber
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

internal fun str(value: JsonElement?): String? = value.asString()?.takeIf { it.isNotEmpty() }

internal fun intOrNull(value: JsonElement?): Int? = value.asNumber()?.takeIf { it.isFinite() }?.toInt()

internal fun maps(value: JsonElement?): List<JsonObject> = value.asArray()?.mapNotNull { it.asObject() }.orEmpty()
