package dev.ccm.orrery.remote.feature.prompts

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.prompts.domain.PromptDraft
import dev.ccm.orrery.remote.feature.prompts.domain.PromptFailure
import dev.ccm.orrery.remote.feature.prompts.domain.PromptList
import dev.ccm.orrery.remote.feature.prompts.domain.SavedPrompt
import dev.ccm.orrery.remote.feature.prompts.domain.draftError
import dev.ccm.orrery.remote.feature.prompts.domain.insertAtCursor
import dev.ccm.orrery.remote.feature.prompts.domain.promptFailureText
import dev.ccm.orrery.remote.feature.prompts.domain.scopeTarget
import dev.ccm.orrery.remote.remote.command.CommandError
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PromptModelTest {
    @Test
    fun listIgnoresBrokenRowsAndReadsCounters() {
        val list = PromptList.parse(
            buildJsonObject {
                put(
                    "items",
                    JsonArray(
                        listOf(
                            promptJson("a", "A", "b", text = "filled", missing = listOf("branch"), local = true),
                            buildJsonObject { put("id", 1) },
                            JsonPrimitive("x"),
                            buildJsonObject { put("id", "z"); put("title", "Z"); put("body", "zz") },
                        ),
                    ),
                )
                put("hidden", 2)
                put("more", 1)
            },
        )
        assertEquals(listOf("a", "z"), list.items.map { it.id })
        assertEquals(2 to 1, list.hidden to list.more)
        assertEquals("filled", list.items[0].insertText)
        assertEquals(listOf("branch"), list.items[0].missing)
        assertTrue(list.items[0].local)
        assertEquals("zz", list.items[1].insertText)
        assertEquals("all", list.items[1].scope)
        assertTrue(PromptList.parse(buildJsonObject { }).items.isEmpty())
    }

    @Test
    fun listKeepsAtMostTwoHundredRows() {
        val rows = (0 until 250).map { promptJson("i$it", "T$it", "b") }
        val list = PromptList.parse(buildJsonObject { put("items", JsonArray(rows)) })
        assertEquals(200, list.items.size)
        assertEquals("i0", list.items.first().id)
    }

    @Test
    fun unknownAndOptionalFieldsAreKept() {
        val prompt = SavedPrompt.parse(
            promptJson(
                "c1",
                "Run tests",
                "npm test",
                extra = mapOf("kind" to JsonPrimitive("command"), "pinned" to JsonPrimitive(true), "vars" to JsonArray(listOf(JsonPrimitive("branch")))),
            ),
        )!!
        assertEquals("command", prompt.kind)
        assertEquals(JsonPrimitive(true), prompt.extra["pinned"])
        assertNotNull(prompt.extra["vars"])
        assertNull(prompt.extra["kind"])
        assertNull(prompt.extra["title"])
        assertNull(SavedPrompt.parse(promptJson("p", "t", "b"))!!.kind)
    }

    @Test
    fun draftIsCheckedAgainstDesktopLimits() {
        assertNull(draftError(PromptDraft(title = "a", body = "b")))
        assertEquals("invalid-title", draftError(PromptDraft(title = " ", body = "b")))
        assertEquals("invalid-title", draftError(PromptDraft(title = "a".repeat(81), body = "b")))
        assertEquals("invalid-body", draftError(PromptDraft(title = "a", body = "  ")))
        assertEquals("invalid-body", draftError(PromptDraft(title = "a", body = "b".repeat(4001))))
        assertNull(draftError(PromptDraft(title = "a".repeat(80), body = "b".repeat(4000))))
    }

    @Test
    fun draftFieldsMatchTheDesktopPayload() {
        val fields = PromptDraft(id = "i", title = " T ", body = "B", scope = "C:\\w").toFields()
        assertEquals(
            buildJsonObject { put("promptId", "i"); put("title", "T"); put("body", "B"); put("scope", "C:\\w") },
            fields,
        )
        assertFalse(PromptDraft(title = "T", body = "B").toFields().containsKey("promptId"))
        assertFalse(PromptDraft(title = "T", body = "B").toFields().containsKey("kind"))
    }

    @Test
    fun editingKeepsTheKindOfTheSavedPrompt() {
        val prompt = SavedPrompt("c", "T", "B", kind = "command")
        assertEquals(JsonPrimitive("command"), PromptDraft.of(prompt).toFields()["kind"])
    }

    @Test
    fun scopeTargetPrefersTheSavedScopeThenTheProject() {
        assertEquals("C:\\w", scopeTarget("C:\\w", "/p"))
        assertEquals("/p", scopeTarget("all", "/p"))
        assertNull(scopeTarget("all", null))
        assertNull(scopeTarget("all", ""))
    }

    @Test
    fun insertPutsTextAtTheCursorAndMovesIt() {
        val r = insertAtCursor("abc def", 3, 3, "X")!!
        assertEquals("abc X def", r.text)
        assertEquals(5, r.cursor)
    }

    @Test
    fun insertAddsASpaceOnlyWhenNeeded() {
        assertEquals("abc X", insertAtCursor("abc", 3, 3, "X")!!.text)
        assertEquals("abc X", insertAtCursor("abc ", 4, 4, "X")!!.text)
        assertEquals("abc\nX", insertAtCursor("abc\n", 4, 4, "X")!!.text)
        assertEquals("X", insertAtCursor("", 0, 0, "X")!!.text)
        assertEquals("Xabc", insertAtCursor("abc", 0, 0, "X")!!.text)
    }

    @Test
    fun insertReplacesASelection() {
        assertEquals("hello there", insertAtCursor("hello world", 6, 11, "there")!!.text)
    }

    @Test
    fun insertKeepsMultiLineAndRefusesToPassTheBoxLimit() {
        assertEquals("a\nb\n", insertAtCursor("", 0, 0, "a\nb\n")!!.text)
        assertNull(insertAtCursor("x".repeat(1990), 1990, 1990, "y".repeat(20)))
        assertEquals(2000, insertAtCursor("x".repeat(1990), 1990, 1990, "y".repeat(9))!!.text.length)
        assertEquals("abc", insertAtCursor("abc", 1, 1, "")!!.text)
    }

    @Test
    fun failuresMapToReadableText() {
        fun res(code: String) = (promptFailureText(PromptFailure(code), null) as UiText.Res).id
        assertEquals(R.string.prompts_err_secret, res("secret"))
        assertEquals(R.string.prompts_err_title, res("invalid-title"))
        assertEquals(R.string.prompts_err_body, res("invalid-body"))
        assertEquals(R.string.prompts_err_full, res("too-many"))
        assertEquals(R.string.prompts_err_not_found, res("not-found"))
        assertEquals(R.string.err_denied, res("denied"))
        assertEquals(R.string.prompts_err_io, res("cancelled"))
        assertEquals(R.string.prompts_err_io, res("whatever"))
        val command = PromptFailure("offline", CommandError("offline", null, null))
        assertEquals(R.string.err_offline, (promptFailureText(command, null) as UiText.Res).id)
    }
}
