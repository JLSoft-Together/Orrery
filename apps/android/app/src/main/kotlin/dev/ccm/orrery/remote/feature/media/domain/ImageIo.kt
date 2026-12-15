package dev.ccm.orrery.remote.feature.media.domain

interface ImageIo {
    val shrink: Shrink

    suspend fun read(uri: String): ByteArray

    suspend fun discard(uri: String)
}
