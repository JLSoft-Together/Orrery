package dev.ccm.orrery.remote.remote.command

import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class DangerRulesTest {
    private val defaults = listOf(
        """\bgit\s+push\b.*\s(?:-f|--force)(?:\s|$)""",
        """\breset\s+--hard\b""",
        """\brm\s+-[a-z]*(?:rf|fr)[a-z]*(?:\s|$)""",
        """\bgit\s+clean\s+-[a-z]*f""",
        """\bdrop\s+(?:table|database)\b""",
        """\bgit\s+branch\s+-d\b""",
    )

    private val rules = DangerRules.of(defaults)

    @Test
    fun matchesEachDefaultAndIgnoresSafeCommands() {
        for (text in listOf(
            "git push -f",
            "git push origin main --force",
            "GIT PUSH --FORCE",
            "git reset --hard HEAD~1",
            "rm -rf /tmp/x",
            "rm -fr build",
            "git clean -fd",
            "DROP TABLE users;",
            "git branch -D old",
            "ls\nrm -rf x",
        )) {
            assertNotNull(text, rules.match(text))
        }
        for (text in listOf("git push", "git push --force-with-lease", "git reset --soft HEAD", "rm -r dir", "echo hello", "")) {
            assertNull(text, rules.match(text))
        }
    }

    @Test
    fun badLongDuplicateAndSurplusRulesAreDropped() {
        val raw = JsonArray(
            listOf(
                JsonPrimitive("(unclosed"),
                JsonPrimitive(""),
                JsonPrimitive("a".repeat(MAX_DANGER_RULE_LENGTH + 1)),
                JsonPrimitive("ok"),
                JsonPrimitive("ok"),
                JsonPrimitive(42),
                JsonNull,
            ),
        )
        assertEquals(listOf("ok"), DangerRules.parse(raw).patterns)
        assertEquals(MAX_DANGER_RULES, DangerRules.of((0 until 50).map { "r$it" }).patterns.size)
        assertTrue(DangerRules.parse(JsonPrimitive("nope")).isEmpty)
        assertTrue(DangerRules.fromHello(null).isEmpty)
        val hello = buildJsonObject { put("dangerRules", JsonArray(defaults.map { JsonPrimitive(it) })) }
        assertFalse(DangerRules.fromHello(hello).isEmpty)
    }

    @Test
    fun guardAsksOnlyOnMatchAndMapsTheOutcome() = runTest {
        var calls = 0
        val seen = mutableListOf<String>()
        fun answer(o: AuthOutcome): suspend (String) -> AuthOutcome = { rule ->
            calls++
            seen += rule
            o
        }
        assertEquals(DangerVerdict.Safe, guardDanger(rules, "ls", answer(AuthOutcome.Success)))
        assertEquals(0, calls)
        suspend fun run(o: AuthOutcome) = guardDanger(rules, "rm -rf x", answer(o))
        assertEquals(DangerVerdict.Authed, run(AuthOutcome.Success))
        assertEquals(DangerVerdict.Authed, run(AuthOutcome.NotAvailable))
        assertEquals(DangerVerdict.Cancelled, run(AuthOutcome.Cancelled))
        assertEquals(DangerVerdict.Cancelled, run(AuthOutcome.Failed))
        assertEquals(4, calls)
        assertEquals(defaults[2], seen.first())
        assertEquals(DangerVerdict.Cancelled, guardDanger(rules, "rm -rf x") { error("x") })
        assertEquals(DangerVerdict.Authed, guardDanger(rules, "rm -rf x", null))
    }
}
