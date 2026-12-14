package dev.ccm.orrery.remote

import android.content.ContentResolver
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import java.io.ByteArrayOutputStream

object ShareIntentReader {
    private const val MAX_IMAGE_BYTES = 8 * 1024 * 1024
    private const val MAX_FILE_BYTES = 1024 * 1024
    private const val MAX_TEXT_CHARS = 1024 * 1024

    fun isShare(intent: Intent?): Boolean = intent?.action == Intent.ACTION_SEND

    @Suppress("DEPRECATION")
    fun read(resolver: ContentResolver, intent: Intent): Map<String, Any?> {
        val mime = intent.type.orEmpty()
        val uri: Uri? = intent.getParcelableExtra(Intent.EXTRA_STREAM)
        if (uri != null) return readStream(resolver, uri, mime)
        val text = intent.getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString()
        if (text.isNullOrBlank()) return mapOf("error" to "empty")
        if (text.length > MAX_TEXT_CHARS) return mapOf("error" to "tooLarge")
        return mapOf(
            "type" to "text",
            "text" to text,
            "subject" to intent.getStringExtra(Intent.EXTRA_SUBJECT),
        )
    }

    private fun readStream(resolver: ContentResolver, uri: Uri, mime: String): Map<String, Any?> {
        val resolved = resolver.getType(uri) ?: mime
        val isImage = resolved.startsWith("image/")
        val isText = resolved.startsWith("text/") || resolved == "application/json" || resolved == "application/x-log"
        if (!isImage && !isText) return mapOf("error" to "unsupported")
        val limit = if (isImage) MAX_IMAGE_BYTES else MAX_FILE_BYTES
        val bytes = try {
            readCapped(resolver, uri, limit)
        } catch (error: Exception) {
            return mapOf("error" to "failed")
        } ?: return mapOf("error" to "tooLarge")
        return mapOf(
            "type" to if (isImage) "image" else "file",
            "name" to displayName(resolver, uri),
            "bytes" to bytes,
        )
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
