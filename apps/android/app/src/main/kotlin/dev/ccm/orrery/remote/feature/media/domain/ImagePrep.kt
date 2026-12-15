package dev.ccm.orrery.remote.feature.media.domain

import kotlin.coroutines.cancellation.CancellationException

const val MAX_IMAGE_SIDE = 2048
const val MAX_IMAGE_BYTES = 8 * 1024 * 1024
const val PICK_JPEG_QUALITY = 85

val SHRINK_SIDES: List<Int> = listOf(MAX_IMAGE_SIDE, 1536, 1024)

enum class ImageKind { Jpeg, Png }

enum class PrepError { Unsupported, TooLarge, Failed }

class PrepFailure(val error: PrepError) : Exception("PrepFailure($error)")

class PreparedImage(val bytes: ByteArray, val kind: ImageKind)

data class ImageSize(val w: Int, val h: Int)

fun interface Shrink {
    suspend fun shrink(bytes: ByteArray, w: Int, h: Int, side: Int): ByteArray
}

private val PNG_MAGIC = intArrayOf(0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A)

private fun u8(b: ByteArray, i: Int): Int = b[i].toInt() and 0xFF

private fun u16(b: ByteArray, i: Int): Int = (u8(b, i) shl 8) or u8(b, i + 1)

private fun u32(b: ByteArray, i: Int): Long =
    (u8(b, i).toLong() shl 24) or (u8(b, i + 1).toLong() shl 16) or (u8(b, i + 2).toLong() shl 8) or u8(b, i + 3).toLong()

fun imageKind(b: ByteArray): ImageKind? {
    if (b.size >= 3 && u8(b, 0) == 0xFF && u8(b, 1) == 0xD8 && u8(b, 2) == 0xFF) return ImageKind.Jpeg
    if (b.size >= 8 && PNG_MAGIC.indices.all { u8(b, it) == PNG_MAGIC[it] }) return ImageKind.Png
    return null
}

fun imageSize(b: ByteArray): ImageSize? = when (imageKind(b)) {
    ImageKind.Png -> pngSize(b)
    ImageKind.Jpeg -> jpegSize(b)
    null -> null
}

private fun pngSize(b: ByteArray): ImageSize? {
    if (b.size < 24) return null
    val w = u32(b, 16)
    val h = u32(b, 20)
    return if (w > 0 && h > 0) ImageSize(w.coerceAtMost(Int.MAX_VALUE.toLong()).toInt(), h.coerceAtMost(Int.MAX_VALUE.toLong()).toInt()) else null
}

private fun jpegSize(b: ByteArray): ImageSize? {
    var i = 2
    while (i + 9 < b.size) {
        if (u8(b, i) != 0xFF) return null
        val marker = u8(b, i + 1)
        if (marker == 0xFF) {
            i++
            continue
        }
        val sof = marker in 0xC0..0xCF && marker != 0xC4 && marker != 0xC8 && marker != 0xCC
        if (sof) {
            val h = u16(b, i + 5)
            val w = u16(b, i + 7)
            return if (w > 0 && h > 0) ImageSize(w, h) else null
        }
        if (marker == 0xD8 || marker == 0x01 || marker in 0xD0..0xD7) {
            i += 2
            continue
        }
        i += 2 + u16(b, i + 2)
    }
    return null
}

fun exceedsSide(w: Int, h: Int): Boolean = w > MAX_IMAGE_SIDE || h > MAX_IMAGE_SIDE

fun fitWithin(w: Int, h: Int, side: Int): ImageSize {
    if (w <= 0 || h <= 0) return ImageSize(w, h)
    val longest = maxOf(w, h)
    if (longest <= side) return ImageSize(w, h)
    val scale = side.toDouble() / longest
    return if (w >= h) {
        ImageSize(side, maxOf(1, Math.round(h * scale).toInt()))
    } else {
        ImageSize(maxOf(1, Math.round(w * scale).toInt()), side)
    }
}

fun sampleSizeFor(w: Int, h: Int, side: Int): Int {
    var sample = 1
    val longest = maxOf(w, h)
    while (longest / (sample * 2) >= side) sample *= 2
    return sample
}

suspend fun prepareImage(raw: ByteArray, shrink: Shrink): PreparedImage {
    val kind = imageKind(raw)
    val size = imageSize(raw)
    if (kind == null || size == null) throw PrepFailure(PrepError.Unsupported)
    var bytes = raw
    var out = kind
    if (exceedsSide(size.w, size.h)) {
        try {
            for (side in SHRINK_SIDES) {
                bytes = shrink.shrink(raw, size.w, size.h, side)
                if (bytes.size <= MAX_IMAGE_BYTES) break
            }
        } catch (error: PrepFailure) {
            throw error
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            throw PrepFailure(PrepError.Failed)
        }
        out = ImageKind.Png
    }
    if (bytes.size > MAX_IMAGE_BYTES) throw PrepFailure(PrepError.TooLarge)
    return PreparedImage(bytes, out)
}
