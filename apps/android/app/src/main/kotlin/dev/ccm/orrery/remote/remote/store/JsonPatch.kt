package dev.ccm.orrery.remote.remote.store

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject

sealed interface PatchResult {
    data class Ok(val value: JsonElement) : PatchResult

    data class Failed(val reason: String) : PatchResult
}

object JsonPatch {
    fun apply(document: JsonElement, ops: JsonArray): PatchResult {
        var root = document
        for (raw in ops) {
            val op = raw as? JsonObject ?: return PatchResult.Failed("op shape")
            val name = op["op"].asString()
            val path = op["path"].asString()
            if (name == null || path == null) return PatchResult.Failed("op fields")
            val tokens = pointer(path) ?: return PatchResult.Failed("pointer $path")
            root = step(root, name, tokens, op) ?: return PatchResult.Failed("$name $path")
        }
        return PatchResult.Ok(root)
    }

    fun pointer(path: String): List<String>? {
        if (path.isEmpty()) return emptyList()
        if (!path.startsWith('/')) return null
        return path.substring(1).split('/').map { it.replace("~1", "/").replace("~0", "~") }
    }

    fun get(root: JsonElement, tokens: List<String>): JsonElement? {
        var node = root
        for (token in tokens) node = child(node, token) ?: return null
        return node
    }

    private fun step(root: JsonElement, name: String, tokens: List<String>, op: JsonObject): JsonElement? {
        val value = op["value"] ?: JsonNull
        return when (name) {
            "add" -> add(root, tokens, value)
            "replace" -> replace(root, tokens, value)
            "remove" -> remove(root, tokens)
            "test" -> get(root, tokens)?.takeIf { it == value }?.let { root }
            "copy" -> {
                val from = op["from"].asString()?.let(::pointer) ?: return null
                val moved = get(root, from) ?: return null
                add(root, tokens, moved)
            }
            "move" -> {
                val from = op["from"].asString()?.let(::pointer) ?: return null
                if (from.size < tokens.size && tokens.subList(0, from.size) == from) return null
                if (from == tokens) return get(root, from)?.let { root }
                val moved = get(root, from) ?: return null
                val without = remove(root, from) ?: return null
                add(without, tokens, moved)
            }
            else -> null
        }
    }

    private fun add(root: JsonElement, tokens: List<String>, value: JsonElement): JsonElement? {
        if (tokens.isEmpty()) return value
        return edit(root, tokens, 0) { parent, last ->
            when (parent) {
                is JsonObject -> JsonObject(LinkedHashMap(parent).apply { put(last, value) })
                is JsonArray -> {
                    val index = index(last, parent.size, allowEnd = true) ?: return@edit null
                    JsonArray(ArrayList(parent).apply { add(index, value) })
                }
                else -> null
            }
        }
    }

    private fun replace(root: JsonElement, tokens: List<String>, value: JsonElement): JsonElement? {
        if (tokens.isEmpty()) return value
        return edit(root, tokens, 0) { parent, last ->
            when (parent) {
                is JsonObject -> if (parent.containsKey(last)) {
                    JsonObject(LinkedHashMap(parent).apply { put(last, value) })
                } else {
                    null
                }
                is JsonArray -> {
                    val index = index(last, parent.size, allowEnd = false)
                    if (index == null || index >= parent.size) null else JsonArray(ArrayList(parent).apply { set(index, value) })
                }
                else -> null
            }
        }
    }

    private fun remove(root: JsonElement, tokens: List<String>): JsonElement? {
        if (tokens.isEmpty()) return null
        return edit(root, tokens, 0) { parent, last ->
            when (parent) {
                is JsonObject -> if (parent.containsKey(last)) JsonObject(LinkedHashMap(parent).apply { remove(last) }) else null
                is JsonArray -> {
                    val index = index(last, parent.size, allowEnd = false)
                    if (index == null || index >= parent.size) null else JsonArray(ArrayList(parent).apply { removeAt(index) })
                }
                else -> null
            }
        }
    }

    private fun edit(
        node: JsonElement,
        tokens: List<String>,
        depth: Int,
        leaf: (JsonElement, String) -> JsonElement?,
    ): JsonElement? {
        val token = tokens[depth]
        if (depth == tokens.size - 1) return leaf(node, token)
        return when (node) {
            is JsonObject -> {
                val child = node[token] ?: return null
                val updated = edit(child, tokens, depth + 1, leaf) ?: return null
                JsonObject(LinkedHashMap(node).apply { put(token, updated) })
            }
            is JsonArray -> {
                val index = index(token, node.size, allowEnd = false)
                if (index == null || index >= node.size) return null
                val updated = edit(node[index], tokens, depth + 1, leaf) ?: return null
                JsonArray(ArrayList(node).apply { set(index, updated) })
            }
            else -> null
        }
    }

    private fun child(node: JsonElement, token: String): JsonElement? = when (node) {
        is JsonObject -> node[token]
        is JsonArray -> index(token, node.size, allowEnd = false)?.takeIf { it < node.size }?.let { node[it] }
        else -> null
    }

    private fun index(token: String, length: Int, allowEnd: Boolean): Int? {
        if (token == "-" && allowEnd) return length
        val index = token.toIntOrNull() ?: return null
        return if (index < 0 || index > length) null else index
    }
}
