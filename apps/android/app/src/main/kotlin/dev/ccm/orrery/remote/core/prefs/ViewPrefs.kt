package dev.ccm.orrery.remote.core.prefs

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

enum class ViewMode {
    Primary,
    Alternate,
    ;

    fun flipped(): ViewMode = if (this == Primary) Alternate else Primary
}

data class ViewPrefs(
    val monitor: ViewMode = ViewMode.Primary,
    val workspace: ViewMode = ViewMode.Primary,
    val language: String = "auto",
    val theme: String = "auto",
    val followDesktop: Boolean = false,
    val termFonts: Map<String, Float> = emptyMap(),
) {
    fun toJson(): JsonObject = JsonObject(
        mapOf(
            "monitor" to JsonPrimitive(monitor.name.lowercase()),
            "workspace" to JsonPrimitive(workspace.name.lowercase()),
            "language" to JsonPrimitive(language),
            "theme" to JsonPrimitive(theme),
            "followDesktop" to JsonPrimitive(followDesktop),
            "termFonts" to JsonObject(termFonts.mapValues { JsonPrimitive(it.value) }),
        ),
    )

    companion object {
        val LANGUAGES = listOf("auto", "vi", "en")
        val THEMES = listOf("auto", "system", "light", "dark")
        const val MAX_TERM_FONTS = 200

        private fun fonts(raw: JsonElement?): Map<String, Float> {
            val map = raw as? JsonObject ?: return emptyMap()
            val out = LinkedHashMap<String, Float>()
            for ((key, value) in map) {
                val p = value as? JsonPrimitive ?: continue
                if (p.isString) continue
                val f = p.content.toFloatOrNull() ?: continue
                if (f.isFinite() && f > 0f) out[key] = f
            }
            return out
        }

        private fun pick(raw: JsonElement?, allowed: List<String>): String {
            val p = raw as? JsonPrimitive ?: return "auto"
            return if (p.isString && p.content in allowed) p.content else "auto"
        }

        private fun mode(raw: JsonElement?): ViewMode {
            val p = raw as? JsonPrimitive
            return if (p != null && p.isString && p.content == "alternate") ViewMode.Alternate else ViewMode.Primary
        }

        fun fromJson(raw: JsonElement?): ViewPrefs {
            val map = raw as? JsonObject ?: return ViewPrefs()
            val follow = map["followDesktop"] as? JsonPrimitive
            return ViewPrefs(
                monitor = mode(map["monitor"]),
                workspace = mode(map["workspace"]),
                language = pick(map["language"], LANGUAGES),
                theme = pick(map["theme"], THEMES),
                followDesktop = follow != null && !follow.isString && follow.content == "true",
                termFonts = fonts(map["termFonts"]),
            )
        }
    }
}
