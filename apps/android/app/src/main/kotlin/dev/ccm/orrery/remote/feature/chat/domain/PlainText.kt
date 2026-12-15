package dev.ccm.orrery.remote.feature.chat.domain

private val M = RegexOption.MULTILINE
private val FENCE = Regex("""^\s*(```|~~~)[^\n]*$""", M)
private val IMAGE = Regex("""!\[([^\]]*)\]\([^)]*\)""")
private val LINK = Regex("""\[([^\]]+)\]\([^)]*\)""")
private val AUTO_LINK = Regex("""<(https?://[^>\s]+)>""")
private val HEADING = Regex("""^\s{0,3}#{1,6}\s+""", M)
private val QUOTE = Regex("""^\s{0,3}>\s?""", M)
private val BULLET = Regex("""^\s*(?:[-*+]|\d{1,3}[.)])\s+""", M)
private val RULE = Regex("""^\s*(?:[-*_]\s*){3,}$""", M)
private val CODE = Regex("""`+([^`]+)`+""")
private val BOLD = Regex("""(\*\*|__)(?=\S)(.+?)(?<=\S)\1""")
private val STAR_ITALIC = Regex("""\*(?=\S)([^*]+?)(?<=\S)\*""")
private val UNDER_ITALIC = Regex("""(?<![A-Za-z0-9_])_(?=\S)([^_]+?)(?<=\S)_(?![A-Za-z0-9_])""")
private val STRIKE = Regex("""~~(?=\S)(.+?)(?<=\S)~~""")
private val SPACE = Regex("""\s+""")

fun plainLine(text: String): String {
    var s = text
    s = FENCE.replace(s, "")
    s = IMAGE.replace(s) { it.groupValues[1] }
    s = LINK.replace(s) { it.groupValues[1] }
    s = AUTO_LINK.replace(s) { it.groupValues[1] }
    s = RULE.replace(s, "")
    s = HEADING.replace(s, "")
    s = QUOTE.replace(s, "")
    s = BULLET.replace(s, "")
    s = CODE.replace(s) { it.groupValues[1] }
    s = BOLD.replace(s) { it.groupValues[2] }
    s = STRIKE.replace(s) { it.groupValues[1] }
    s = STAR_ITALIC.replace(s) { it.groupValues[1] }
    s = UNDER_ITALIC.replace(s) { it.groupValues[1] }
    return SPACE.replace(s, " ").trim()
}

fun sameName(a: String, b: String): Boolean = a.trim().lowercase() == b.trim().lowercase()
