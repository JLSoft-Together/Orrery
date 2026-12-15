package dev.ccm.orrery.remote.remote.command

import java.util.regex.PatternSyntaxException
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

const val MAX_DANGER_RULES = 32
const val MAX_DANGER_RULE_LENGTH = 200

enum class AuthOutcome { Success, Cancelled, NotAvailable, Failed }

enum class DangerVerdict { Safe, Authed, Cancelled }

class DangerRules private constructor(val patterns: List<String>, private val compiled: List<Regex>) {
    val isEmpty: Boolean get() = compiled.isEmpty()

    fun match(text: String): String? {
        if (compiled.isEmpty()) return null
        val lines = listOf(text.trim()) + text.split('\n').map { it.trim() }
        for (i in compiled.indices) {
            for (line in lines) {
                if (line.isNotEmpty() && compiled[i].containsMatchIn(line)) return patterns[i]
            }
        }
        return null
    }

    override fun equals(other: Any?): Boolean = other is DangerRules && other.patterns == patterns

    override fun hashCode(): Int = patterns.hashCode()

    companion object {
        val None = DangerRules(emptyList(), emptyList())

        fun parse(raw: JsonElement?): DangerRules {
            val list = raw as? JsonArray ?: return None
            return of(list.map { item -> (item as? JsonPrimitive)?.takeIf { it.isString }?.content })
        }

        fun of(items: List<String?>): DangerRules {
            val patterns = mutableListOf<String>()
            val compiled = mutableListOf<Regex>()
            for (item in items) {
                if (patterns.size >= MAX_DANGER_RULES) break
                if (item.isNullOrEmpty()) continue
                if (item.length > MAX_DANGER_RULE_LENGTH || item in patterns) continue
                val regex = try {
                    Regex(item, RegexOption.IGNORE_CASE)
                } catch (error: PatternSyntaxException) {
                    continue
                }
                compiled += regex
                patterns += item
            }
            return DangerRules(patterns, compiled)
        }

        fun fromHello(hello: JsonObject?): DangerRules = parse(hello?.get("dangerRules"))
    }
}

fun authPassed(outcome: AuthOutcome): Boolean = outcome == AuthOutcome.Success || outcome == AuthOutcome.NotAvailable

suspend fun guardDanger(
    rules: DangerRules,
    text: String,
    authenticate: (suspend (rule: String) -> AuthOutcome)?,
): DangerVerdict {
    val rule = rules.match(text) ?: return DangerVerdict.Safe
    if (authenticate == null) return DangerVerdict.Authed
    return try {
        if (authPassed(authenticate(rule))) DangerVerdict.Authed else DangerVerdict.Cancelled
    } catch (error: CancellationException) {
        throw error
    } catch (error: Exception) {
        DangerVerdict.Cancelled
    }
}
