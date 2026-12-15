package dev.ccm.orrery.remote.feature.share.data

import android.content.ContentResolver
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import dev.ccm.orrery.remote.feature.share.domain.MAX_SHARE_FILE_BYTES
import dev.ccm.orrery.remote.feature.share.domain.MAX_SHARE_IMAGE_BYTES
import dev.ccm.orrery.remote.feature.share.domain.RawShare
import dev.ccm.orrery.remote.feature.share.domain.ShareParse
import dev.ccm.orrery.remote.feature.share.domain.classifyShare
import java.io.ByteArrayOutputStream

object ShareIntentReader {
    private const val MAX_TEXT_CHARS = 1024 * 1024

    fun isShare(intent: Intent?): Boolean = intent?.action == Intent.ACTION_SEND

    @Suppress("DEPRECATION")
    fun read(resolver: ContentResolver, intent: Intent): ShareParse {
        val mime = intent.type.orEmpty()
        val uri: Uri? = intent.getParcelableExtra(Intent.EXTRA_STREAM)
        if (uri != null) return classifyShare(readStream(resolver, uri, mime))
        val text = intent.getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString()
        if (text.isNullOrBlank()) return classifyShare(RawShare(error = "empty"))
        if (text.length > MAX_TEXT_CHARS) return classifyShare(RawShare(error = "tooLarge"))
        return classifyShare(RawShare(type = "text", text = text, subject = intent.getStringExtra(Intent.EXTRA_SUBJECT)))
    }

    private fun readStream(resolver: ContentResolver, uri: Uri, mime: String): RawShare {
        val resolved = resolver.getType(uri) ?: mime
        val isImage = resolved.startsWith("image/")
        val isText = resolved.startsWith("text/") || resolved == "application/json" || resolved == "application/x-log"
        if (!isImage && !isText) return RawShare(error = "unsupported")
        val limit = if (isImage) MAX_SHARE_IMAGE_BYTES else MAX_SHARE_FILE_BYTES
        val bytes = try {
            readCapped(resolver, uri, limit)
        } catch (error: Exception) {
            return RawShare(error = "failed")
        } ?: return RawShare(error = "tooLarge")
        return RawShare(type = if (isImage) "image" else "file", name = displayName(resolver, uri), bytes = bytes)
    }

    private fun readCapped(resolver: ContentResolver, uri: Uri, limit: Int): ByteArray? {
        resolver.openInputStream(uri).use { input ->
            if (input == null) throw IllegalStateException("no stream")
            val out = ByteArrayOutputStream()
            val buffer = ByteArray(16 * 1024)
            while (true) {
                val n = input.read(buffer)
                if (n < 0) break
                out.write(buffer, 0, n)
                if (out.size() > limit) return null
            }
            return out.toByteArray()
        }
    }

    private fun displayName(resolver: ContentResolver, uri: Uri): String? {
        try {
            resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
                if (cursor.moveToFirst()) return cursor.getString(0)
            }
        } catch (error: Exception) {
            return uri.lastPathSegment
        }
        return uri.lastPathSegment
    }
}
