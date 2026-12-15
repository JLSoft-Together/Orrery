package dev.ccm.orrery.remote.feature.share.domain

const val MAX_SHARE_TEXT_BYTES = 32 * 1024
const val MAX_SHARE_FILE_BYTES = 1024 * 1024
const val MAX_SHARE_RAW_TEXT_BYTES = 2 * 1024 * 1024
const val MAX_SHARE_IMAGE_BYTES = 8 * 1024 * 1024
const val SECRET_MASK = "[removed]"

enum class ShareKind { Text, Url, Image, File }

enum class ShareIssue { Empty, TooLarge, Unsupported }

class SharedContent(
    val kind: ShareKind,
    val text: String = "",
    val name: String? = null,
    val bytes: ByteArray? = null,
    val subject: String? = null,
)

sealed interface ShareParse {
    data class Ok(val content: SharedContent) : ShareParse

    data class Fail(val issue: ShareIssue) : ShareParse
}

class RawShare(
    val type: String? = null,
    val text: String? = null,
    val subject: String? = null,
    val name: String? = null,
    val bytes: ByteArray? = null,
    val error: String? = null,
)

data class SecretHit(val start: Int, val end: Int)

private val secretPatterns = listOf(
    Regex("""-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?(?:-----END [A-Z ]*PRIVATE KEY-----|$)"""),
    Regex("""\bAKIA[0-9A-Z]{16}\b"""),
    Regex("""\bgh[pousr]_[A-Za-z0-9]{30,}"""),
    Regex("""\bgithub_pat_[A-Za-z0-9_]{40,}"""),
    Regex("""\bsk-[A-Za-z0-9_-]{20,}"""),
    Regex("""\bxox[baprs]-[A-Za-z0-9-]{10,}"""),
    Regex("""\bAIza[0-9A-Za-z_-]{35}"""),
    Regex("""\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}"""),
    Regex("""\bBearer\s+[A-Za-z0-9._~+/=-]{20,}"""),
)

private val assignment = Regex(
    """(?:password|passwd|pwd|secret|token|api[_-]?key|access[_-]?key|auth)\w*["']?\s*[:=]\s*["']?([^\s"']{6,})""",
    RegexOption.IGNORE_CASE,
)

fun findSecrets(text: String): List<SecretHit> {
    if (text.isEmpty()) return emptyList()
    val hits = ArrayList<SecretHit>()
    for (pattern in secretPatterns) {
        for (m in pattern.findAll(text)) hits += SecretHit(m.range.first, m.range.last + 1)
    }
    for (m in assignment.findAll(text)) {
        val value = m.groupValues[1]
        val end = m.range.last + 1
        hits += SecretHit(end - value.length, end)
    }
    hits.sortBy { it.start }
    val merged = ArrayList<SecretHit>()
    for (hit in hits) {
        val last = merged.lastOrNull()
        if (last != null && hit.start <= last.end) {
            merged[merged.lastIndex] = SecretHit(last.start, maxOf(last.end, hit.end))
        } else {
            merged += hit
        }
    }
    return merged
}

fun maskSecrets(text: String, hits: List<SecretHit>): String {
    if (hits.isEmpty()) return text
    val out = StringBuilder()
    var at = 0
    for (hit in hits) {
        out.append(text, at, hit.start).append(SECRET_MASK)
        at = hit.end
    }
    out.append(text, at, text.length)
    return out.toString()
}

data class FittedText(val text: String, val truncated: Boolean)

fun fitText(text: String, maxBytes: Int = MAX_SHARE_TEXT_BYTES, keepTail: Boolean = false): FittedText {
    val raw = text.toByteArray(Charsets.UTF_8)
    if (raw.size <= maxBytes) return FittedText(text, false)
    val slice = if (keepTail) raw.copyOfRange(raw.size - maxBytes, raw.size) else raw.copyOfRange(0, maxBytes)
    return FittedText(String(slice, Charsets.UTF_8).replace("�", ""), true)
}

private val urlOnly = Regex("""^https?://\S+$""", RegexOption.IGNORE_CASE)

fun isSingleUrl(text: String): Boolean = urlOnly.matches(text.trim())

private fun isJpeg(b: ByteArray) = b.size >= 3 && b[0] == 0xFF.toByte() && b[1] == 0xD8.toByte() && b[2] == 0xFF.toByte()

private fun isPng(b: ByteArray): Boolean {
    val magic = intArrayOf(0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A)
    return b.size >= magic.size && magic.indices.all { (b[it].toInt() and 0xFF) == magic[it] }
}

fun classifyShare(raw: RawShare): ShareParse {
    if (raw.error == "tooLarge") return ShareParse.Fail(ShareIssue.TooLarge)
    if (raw.error != null) return ShareParse.Fail(ShareIssue.Unsupported)
    val bytes = raw.bytes
    return when (raw.type) {
        "text" -> {
            val text = raw.text
            if (text == null || text.isBlank()) return ShareParse.Fail(ShareIssue.Empty)
            if (text.toByteArray(Charsets.UTF_8).size > MAX_SHARE_RAW_TEXT_BYTES) return ShareParse.Fail(ShareIssue.TooLarge)
            val trimmed = text.trim()
            val subject = raw.subject?.trim()?.takeIf { it.isNotEmpty() }
            ShareParse.Ok(SharedContent(if (isSingleUrl(trimmed)) ShareKind.Url else ShareKind.Text, text = trimmed, subject = subject))
        }
        "image" -> when {
            bytes == null || bytes.isEmpty() -> ShareParse.Fail(ShareIssue.Empty)
            bytes.size > MAX_SHARE_IMAGE_BYTES -> ShareParse.Fail(ShareIssue.TooLarge)
            !isJpeg(bytes) && !isPng(bytes) -> ShareParse.Fail(ShareIssue.Unsupported)
            else -> ShareParse.Ok(SharedContent(ShareKind.Image, bytes = bytes, name = raw.name))
        }
        "file" -> when {
            bytes == null || bytes.isEmpty() -> ShareParse.Fail(ShareIssue.Empty)
            bytes.size > MAX_SHARE_FILE_BYTES -> ShareParse.Fail(ShareIssue.TooLarge)
            else -> {
                val text = String(bytes, Charsets.UTF_8)
                when {
                    text.contains('\u0000') -> ShareParse.Fail(ShareIssue.Unsupported)
                    text.isBlank() -> ShareParse.Fail(ShareIssue.Empty)
                    else -> ShareParse.Ok(SharedContent(ShareKind.File, text = text, name = raw.name))
                }
            }
        }
        else -> ShareParse.Fail(ShareIssue.Unsupported)
    }
}

data class SharePlan(val text: String, val truncated: Boolean, val secrets: Int)

fun planShare(content: SharedContent, dropSecrets: Boolean): SharePlan {
    if (content.kind == ShareKind.Image) return SharePlan("", truncated = false, secrets = 0)
    val fitted = fitText(content.text, keepTail = content.kind == ShareKind.File)
    val hits = findSecrets(fitted.text)
    val body = if (dropSecrets) maskSecrets(fitted.text, hits) else fitted.text
    return SharePlan(composeShareText(content, body), fitted.truncated, hits.size)
}

fun composeShareText(content: SharedContent, body: String): String = when (content.kind) {
    ShareKind.Url -> {
        val subject = content.subject
        if (!subject.isNullOrEmpty() && subject != body) "$subject\n$body" else body
    }
    ShareKind.File -> {
        val name = content.name
        val head = if (name.isNullOrEmpty()) "" else "$name\n"
        val fence = if (body.contains("```")) "````" else "```"
        "$head$fence\n${body.trimEnd()}\n$fence"
    }
    ShareKind.Text, ShareKind.Image -> body
}

fun quoteSharedPath(path: String): String = if (path.any { it.isWhitespace() }) "\"$path\"" else path
