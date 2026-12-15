package dev.ccm.orrery.remote.feature.away.data

import dev.ccm.orrery.remote.feature.away.domain.AwayMark
import dev.ccm.orrery.remote.feature.away.domain.timeOf
import dev.ccm.orrery.remote.feature.away.engine.AwayStore
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import java.io.File
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

class FileAwayStore(private val dir: File, private val io: CoroutineDispatcher) : AwayStore {
    private val file get() = File(dir, "away_marks.json")

    override suspend fun load(): Map<String, AwayMark> = withContext(io) {
        try {
            if (!file.exists()) return@withContext emptyMap()
            val root = Json.parseToJsonElement(file.readText()).asObject() ?: return@withContext emptyMap()
            val out = LinkedHashMap<String, AwayMark>()
            for ((id, raw) in root) markOf(raw)?.let { out[id] = it }
            out
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            emptyMap()
        }
    }

    override suspend fun save(marks: Map<String, AwayMark>) {
        withContext(io) {
            try {
                dir.mkdirs()
                val tmp = File(dir, "away_marks.json.tmp")
                tmp.writeText(encode(marks).toString())
                if (!tmp.renameTo(file)) {
                    file.delete()
                    tmp.renameTo(file)
                }
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                return@withContext
            }
        }
    }

    companion object {
        fun encode(marks: Map<String, AwayMark>): JsonObject = buildJsonObject {
            for ((id, mark) in marks) {
                put(
                    id,
                    buildJsonObject {
                        put("leftAt", JsonPrimitive(mark.leftAt))
                        put("ref", mark.ref?.let { JsonPrimitive(it) } ?: JsonNull)
                        put("statuses", buildJsonObject { for ((k, v) in mark.statuses) put(k, JsonPrimitive(v)) })
                    },
                )
            }
        }

        fun markOf(raw: kotlinx.serialization.json.JsonElement?): AwayMark? {
            val obj = raw.asObject() ?: return null
            val left = timeOf(obj["leftAt"]) ?: return null
            val statuses = LinkedHashMap<String, String>()
            for ((k, v) in obj["statuses"].asObject().orEmpty()) v.asString()?.let { statuses[k] = it }
            return AwayMark(left, timeOf(obj["ref"]), statuses)
        }
    }
}
