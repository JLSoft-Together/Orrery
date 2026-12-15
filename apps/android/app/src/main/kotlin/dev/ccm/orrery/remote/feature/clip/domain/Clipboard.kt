package dev.ccm.orrery.remote.feature.clip.domain

interface Clipboard {
    suspend fun read(): String?

    suspend fun write(text: String)
}
