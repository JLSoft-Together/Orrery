package dev.ccm.orrery.remote.feature.media.domain

import java.util.concurrent.atomic.AtomicBoolean
import kotlin.coroutines.cancellation.CancellationException

enum class MediaError { CameraDenied, Unsupported, TooLarge, Busy, Offline, Denied, Role, Interrupted, Failed }

class MediaFailure(val error: MediaError) : Exception("MediaFailure($error)")

private fun PrepError.toMedia(): MediaError = when (this) {
    PrepError.Unsupported -> MediaError.Unsupported
    PrepError.TooLarge -> MediaError.TooLarge
    PrepError.Failed -> MediaError.Failed
}

private fun PutError.toMedia(): MediaError = when (this) {
    PutError.Denied -> MediaError.Denied
    PutError.Role -> MediaError.Role
    PutError.Offline -> MediaError.Offline
    PutError.Expired, PutError.Order -> MediaError.Interrupted
    PutError.Busy -> MediaError.Busy
    PutError.TooLarge -> MediaError.TooLarge
    PutError.Image -> MediaError.Unsupported
    PutError.Failed -> MediaError.Failed
}

class MediaFlow(
    private val call: DeskCall,
    private val prefs: MediaPrefs,
    private val shrink: Shrink,
) {
    private val flag = AtomicBoolean(false)

    val sending: Boolean
        get() = flag.get()

    suspend fun sendImage(root: String, pick: suspend () -> ByteArray?): PutResult? {
        if (!flag.compareAndSet(false, true)) throw MediaFailure(MediaError.Busy)
        try {
            val raw = pick() ?: return null
            val prepared = prepareImage(raw, shrink)
            return putImage(call, root, prepared.bytes)
        } catch (error: MediaFailure) {
            throw error
        } catch (error: PrepFailure) {
            throw MediaFailure(error.error.toMedia())
        } catch (error: PutFailure) {
            throw MediaFailure(error.error.toMedia())
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            throw MediaFailure(MediaError.Failed)
        } finally {
            flag.set(false)
        }
    }

    suspend fun shouldOfferIgnore(root: String): Boolean = !prefs.ignoreAsked(root)

    suspend fun declineIgnore(root: String) = prefs.markIgnoreAsked(root)

    suspend fun acceptIgnore(root: String): IgnoreResult {
        prefs.markIgnoreAsked(root)
        return addInboxIgnore(call, root)
    }
}

fun insertPath(text: String, path: String): String {
    val quoted = if (path.any { it.isWhitespace() }) "\"$path\"" else path
    if (text.isEmpty()) return "$quoted "
    val gap = if (text.endsWith(" ") || text.endsWith("\n")) "" else " "
    return "$text$gap$quoted "
}
