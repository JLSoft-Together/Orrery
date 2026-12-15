package dev.ccm.orrery.remote.core.prefs

import java.io.File
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json

interface ViewPrefsStore {
    suspend fun load(): ViewPrefs

    suspend fun save(prefs: ViewPrefs)
}

class FileViewPrefsStore(private val dir: File, private val io: CoroutineDispatcher) : ViewPrefsStore {
    private val file: File
        get() = File(dir, FILE)

    override suspend fun load(): ViewPrefs = withContext(io) {
        try {
            val target = file
            if (!target.exists()) ViewPrefs() else ViewPrefs.fromJson(Json.parseToJsonElement(target.readText()))
        } catch (_: Exception) {
            ViewPrefs()
        }
    }

    override suspend fun save(prefs: ViewPrefs): Unit = withContext(io) {
        try {
            dir.mkdirs()
            val temp = File(dir, "$FILE.tmp")
            temp.writeText(prefs.toJson().toString())
            if (!temp.renameTo(file)) {
                file.writeText(prefs.toJson().toString())
                temp.delete()
            }
        } catch (_: Exception) {
            return@withContext
        }
    }

    companion object {
        const val FILE = "view_prefs.json"
    }
}
