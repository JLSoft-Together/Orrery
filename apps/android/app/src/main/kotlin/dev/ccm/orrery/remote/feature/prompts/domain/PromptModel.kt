package dev.ccm.orrery.remote.feature.prompts.domain

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.intOrNull

const val PROMPTS_CAP = "prompts"
const val MAX_PROMPT_TITLE = 80
const val MAX_PROMPT_BODY = 4000
const val COMPOSER_LIMIT = 2000
const val SCOPE_ALL = "all"
const val MAX_PROMPT_ITEMS = 200
const val KIND_COMMAND = "command"

private val KNOWN_FIELDS = setOf("id", "title", "body", "scope", "text", "missing", "local", "kind")

data class SavedPrompt(
    val id: String,
    val title: String,
    val body: String,
    val scope: String = SCOPE_ALL,
    val text: String? = null,
    val missing: List<String> = emptyList(),
    val local: Boolean = false,
    val kind: String? = null,
    val extra: JsonObject = JsonObject(emptyMap()),
) {
    val insertText: String
        get() = text ?: body

    companion object {
        fun parse(raw: JsonElement?): SavedPrompt? {
            val obj = raw as? JsonObject ?: return null
            val id = obj.string("id") ?: return null
            val title = obj.string("title") ?: return null
            val body = obj.string("body") ?: return null
            val missing = (obj["missing"] as? JsonArray)?.mapNotNull { it.asText() }.orEmpty()
            return SavedPrompt(
                id = id,
                title = title,
                body = body,
                scope = obj.string("scope") ?: SCOPE_ALL,
                text = obj.string("text"),
                missing = missing,
                local = (obj["local"] as? JsonPrimitive)?.takeIf { !it.isString }?.booleanOrNull == true,
                kind = obj.string("kind"),
                extra = JsonObject(obj.filterKeys { it !in KNOWN_FIELDS }),
            )
        }
    }
}

data class PromptDraft(
    val id: String? = null,
    val title: String,
    val body: String,
    val scope: String = SCOPE_ALL,
    val kind: String? = null,
) {
    fun toFields(): JsonObject = buildJsonObject {
        if (id != null) put("promptId", JsonPrimitive(id))
        put("title", JsonPrimitive(title.trim()))
        put("body", JsonPrimitive(body))
        put("scope", JsonPrimitive(scope))
        if (kind != null) put("kind", JsonPrimitive(kind))
    }

    companion object {
        fun of(prompt: SavedPrompt): PromptDraft = PromptDraft(prompt.id, prompt.title, prompt.body, prompt.scope, prompt.kind)
    }
}

data class PromptList(
    val items: List<SavedPrompt> = emptyList(),
    val hidden: Int = 0,
    val more: Int = 0,
) {
    companion object {
        fun parse(data: JsonObject): PromptList {
            val raw = data["items"] as? JsonArray
            return PromptList(
                items = raw?.take(MAX_PROMPT_ITEMS)?.mapNotNull { SavedPrompt.parse(it) }.orEmpty(),
                hidden = (data["hidden"] as? JsonPrimitive)?.takeIf { !it.isString }?.intOrNull ?: 0,
                more = (data["more"] as? JsonPrimitive)?.takeIf { !it.isString }?.intOrNull ?: 0,
            )
        }
    }
}

const val ERR_INVALID_TITLE = "invalid-title"
const val ERR_INVALID_BODY = "invalid-body"

fun draftError(draft: PromptDraft): String? {
    val title = draft.title.trim()
    if (title.isEmpty() || title.length > MAX_PROMPT_TITLE) return ERR_INVALID_TITLE
    if (draft.body.isBlank() || draft.body.length > MAX_PROMPT_BODY) return ERR_INVALID_BODY
    return null
}

fun scopeTarget(scope: String, root: String?): String? = if (scope != SCOPE_ALL) scope else root?.takeIf { it.isNotEmpty() }

private fun JsonObject.string(key: String): String? = (this[key] as? JsonPrimitive)?.takeIf { it.isString }?.content

private fun JsonElement.asText(): String? = (this as? JsonPrimitive)?.takeIf { it.isString }?.content
