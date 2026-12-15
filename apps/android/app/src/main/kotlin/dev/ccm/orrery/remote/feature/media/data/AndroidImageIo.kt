package dev.ccm.orrery.remote.feature.media.data

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.media.ExifInterface
import android.net.Uri
import androidx.core.content.FileProvider
import dev.ccm.orrery.remote.feature.media.domain.ImageIo
import dev.ccm.orrery.remote.feature.media.domain.ImageKind
import dev.ccm.orrery.remote.feature.media.domain.MAX_IMAGE_SIDE
import dev.ccm.orrery.remote.feature.media.domain.PICK_JPEG_QUALITY
import dev.ccm.orrery.remote.feature.media.domain.PrepError
import dev.ccm.orrery.remote.feature.media.domain.PrepFailure
import dev.ccm.orrery.remote.feature.media.domain.Shrink
import dev.ccm.orrery.remote.feature.media.domain.fitWithin
import dev.ccm.orrery.remote.feature.media.domain.imageKind
import dev.ccm.orrery.remote.feature.media.domain.sampleSizeFor
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.File
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.withContext

class AndroidImageIo(private val context: Context, private val dispatcher: CoroutineDispatcher) : ImageIo {
    override val shrink: Shrink = Shrink { bytes, w, h, side ->
        withContext(dispatcher) { scaled(bytes, w, h, side, rotate = 0).encode(Bitmap.CompressFormat.PNG, 100) }
    }

    override suspend fun read(uri: String): ByteArray = withContext(dispatcher) {
        val raw = context.contentResolver.openInputStream(Uri.parse(uri))?.use { it.readBytes() } ?: throw PrepFailure(PrepError.Failed)
        reencode(raw)
    }

    override suspend fun discard(uri: String) {
        withContext(dispatcher) {
            val parsed = Uri.parse(uri)
            if (parsed.authority == authority(context)) File(context.cacheDir, "media/" + (parsed.lastPathSegment ?: return@withContext)).delete()
        }
    }

    private fun reencode(raw: ByteArray): ByteArray {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeByteArray(raw, 0, raw.size, bounds)
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return raw
        val png = imageKind(raw) == ImageKind.Png
        val rotate = if (png) 0 else orientation(raw)
        val bitmap = scaled(raw, bounds.outWidth, bounds.outHeight, MAX_IMAGE_SIDE, rotate)
        return if (png) bitmap.encode(Bitmap.CompressFormat.PNG, 100) else bitmap.encode(Bitmap.CompressFormat.JPEG, PICK_JPEG_QUALITY)
    }

    private fun scaled(raw: ByteArray, w: Int, h: Int, side: Int, rotate: Int): Bitmap {
        val options = BitmapFactory.Options().apply { inSampleSize = sampleSizeFor(w, h, side) }
        val decoded = BitmapFactory.decodeByteArray(raw, 0, raw.size, options) ?: throw PrepFailure(PrepError.Failed)
        val target = fitWithin(w, h, side)
        var out = decoded
        if (decoded.width != target.w || decoded.height != target.h) {
            out = Bitmap.createScaledBitmap(decoded, target.w, target.h, true)
            if (out !== decoded) decoded.recycle()
        }
        if (rotate != 0) {
            val turned = Bitmap.createBitmap(out, 0, 0, out.width, out.height, Matrix().apply { postRotate(rotate.toFloat()) }, true)
            if (turned !== out) out.recycle()
            out = turned
        }
        return out
    }

    private fun orientation(raw: ByteArray): Int = try {
        when (ExifInterface(ByteArrayInputStream(raw)).getAttributeInt(ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL)) {
            ExifInterface.ORIENTATION_ROTATE_90 -> 90
            ExifInterface.ORIENTATION_ROTATE_180 -> 180
            ExifInterface.ORIENTATION_ROTATE_270 -> 270
            else -> 0
        }
    } catch (error: Exception) {
        0
    }

    private fun Bitmap.encode(format: Bitmap.CompressFormat, quality: Int): ByteArray {
        val out = ByteArrayOutputStream()
        val ok = compress(format, quality, out)
        recycle()
        if (!ok) throw PrepFailure(PrepError.Failed)
        return out.toByteArray()
    }

    companion object {
        fun authority(context: Context): String = context.packageName + ".media"

        fun cameraUri(context: Context): Uri {
            val dir = File(context.cacheDir, "media").apply { mkdirs() }
            val file = File(dir, "shot-" + System.currentTimeMillis() + ".jpg")
            return FileProvider.getUriForFile(context, authority(context), file)
        }
    }
}
