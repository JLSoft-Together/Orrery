package dev.ccm.orrery.remote.feature.chat.domain

import java.io.File
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test

class ChatProtocolTest {
    private fun tsFile(): File? = listOf("../../../packages/shared/src/remote.ts", "../../packages/shared/src/remote.ts")
        .map(::File)
        .firstOrNull { it.isFile }

    private fun tsConst(source: String, name: String): Int {
        val m = Regex("export const $name = ([0-9* ]+)\r?\n").find(source)!!
        return m.groupValues[1].split('*').map { it.trim().toInt() }.reduce { a, b -> a * b }
    }

    private fun tsList(source: String, name: String): List<String> {
        val m = Regex("export const $name = \\[([^\\]]*)\\]").find(source)!!
        return Regex("'([a-z]+)'").findAll(m.groupValues[1]).map { it.groupValues[1] }.toList()
    }

    @Test
    fun limitsAndEnumsMatchSharedTypeScript() {
        val file = tsFile()
        assumeTrue(file != null)
        val ts = file!!.readText()
        assertEquals(tsConst(ts, "REMOTE_CHAT_PROTO"), ChatLimits.PROTO)
        assertEquals(tsConst(ts, "REMOTE_CHAT_PAGE"), ChatLimits.PAGE)
        assertEquals(tsConst(ts, "REMOTE_CHAT_PAGE_MAX"), ChatLimits.PAGE_MAX)
        assertEquals(tsConst(ts, "REMOTE_CHAT_WATCH_MAX"), ChatLimits.WATCH_MAX)
        assertEquals(tsConst(ts, "REMOTE_CHAT_ME_MAX"), ChatLimits.ME_MAX)
        assertEquals(tsConst(ts, "REMOTE_CHAT_AI_MAX"), ChatLimits.AI_MAX)
        assertEquals(tsConst(ts, "REMOTE_CHAT_TOOLS_MAX"), ChatLimits.TOOLS_MAX)
        assertEquals(tsConst(ts, "REMOTE_CHAT_FILES_MAX"), ChatLimits.FILES_MAX)
        assertEquals(tsConst(ts, "REMOTE_CHAT_LAST_MAX"), ChatLimits.LAST_MAX)
        assertEquals(tsConst(ts, "REMOTE_CHAT_ID_MAX"), ChatLimits.ID_MAX)
        assertEquals(tsConst(ts, "REMOTE_MENU_ITEMS_MAX"), ChatLimits.MENU_ITEMS_MAX)
        assertEquals(tsList(ts, "REMOTE_CHAT_TOOL_CATS"), ChatToolCat.entries.map { it.name.lowercase() })
        assertEquals(tsList(ts, "REMOTE_CHAT_SYS_KINDS"), ChatSysKind.entries.map { it.name.lowercase() })
    }

    @Test
    fun itemsParseTolerantlyAndUnknownKindsAreSkipped() {
        val tools = buildJsonObject {
            put("id", "t1")
            put("k", "tools")
            put("seq", 1400)
            put("rev", 2)
            put("sum", buildJsonObject { put("edit", 2); put("run", 1); put("future", 3); put("read", 0) })
            put(
                "items",
                JsonArray(
                    listOf(
                        buildJsonObject { put("tool", "Edit"); put("cat", "edit"); put("target", "auth/google.ts") },
                        buildJsonObject { put("tool", "Bash"); put("cat", "run"); put("target", "npm test"); put("err", true) },
                        buildJsonObject { put("tool", "Zap"); put("cat", "teleport") },
                        buildJsonObject { put("cat", "edit") },
                    ),
                ),
            )
            put("more", 4)
        }
        val files = buildJsonObject {
            put("id", "f1")
            put("k", "files")
            put("seq", 1500)
            put("rev", 0)
            put("root", "C:\\work\\api")
            put(
                "files",
                JsonArray(
                    listOf(
                        buildJsonObject { put("path", "auth/google.ts"); put("add", 2); put("del", 1) },
                        buildJsonObject { put("path", "test/auth.test.ts"); put("add", 14) },
                        buildJsonObject { put("path", "~/notes.md"); put("out", true) },
                    ),
                ),
            )
        }
        val raw = buildJsonObject {
            put("paneKey", "p1")
            put("agent", "codex")
            put("gen", "g1")
            put("older", 1200)
            put("extra", buildJsonObject { put("ignored", true) })
            put(
                "items",
                JsonArray(
                    listOf(
                        me("m1", 1300, "Sửa lỗi"),
                        tools,
                        files,
                        sysItem("s1", 1600, "stop"),
                        sysItem("s2", 1700, "dance"),
                        buildJsonObject { put("id", "x1"); put("k", "thinking"); put("seq", 1800); put("rev", 0); put("text", "secret") },
                        buildJsonObject { put("id", ""); put("k", "me"); put("seq", 1900); put("text", "no id") },
                        buildJsonObject { put("id", "n1"); put("k", "ai"); put("text", "no seq") },
                        ai("a1", 2000, "**done**"),
                    ),
                ),
            )
        }
        val page = ChatPage.parse(raw)!!
        assertEquals(ChatAgent.Codex, page.agent)
        assertEquals(1200L, page.older)
        assertEquals(listOf("m1", "t1", "f1", "s1", "a1"), page.items.map { it.id })
        val t = page.items[1] as ChatTools
        assertEquals(mapOf(ChatToolCat.Edit to 2, ChatToolCat.Run to 1, ChatToolCat.Other to 3), t.sum)
        assertEquals(listOf(ChatToolCat.Edit, ChatToolCat.Run, ChatToolCat.Other), t.items.map { it.cat })
        assertTrue(t.items[1].err)
        assertEquals(4, t.more)
        val f = page.items[2] as ChatFiles
        assertEquals(16 to 1, f.added to f.removed)
        assertTrue(f.files.last().outside)
        assertEquals(ChatSysKind.Stop, (page.items[3] as ChatSys).kind)
    }

    @Test
    fun logDedupesByIdKeepsHighestRevSortsBySeq() {
        var log = ChatLog("p1").addPage(pageOf(page(listOf(me("m2", 900), ai("a2", 950, "part", rev = 1)), paneKey = "p1", older = 500)))
        val step = log.apply(eventOf(itemsEvent(listOf(ai("a2", 950, "full", rev = 3), ai("a2", 950, "old", rev = 2), me("m3", 1000)), paneKey = "p1")))
        assertTrue(step.changed)
        log = step.log
        assertEquals(listOf("m2", "a2", "m3"), log.items.map { it.id })
        assertEquals("full", (log.items[1] as ChatAi).text)

        log = log.addPage(pageOf(page(listOf(me("m1", 100), ai("a1", 200), me("m2", 900)), paneKey = "p1", older = null)))
        assertEquals(listOf("m1", "a1", "m2", "a2", "m3"), log.items.map { it.id })
        assertFalse(log.hasOlder)

        log = log.addPage(pageOf(page(listOf(me("m3", 1000)), paneKey = "p1", older = 800)))
        assertFalse(log.hasOlder)
    }

    @Test
    fun olderCursorOnlyMovesBackward() {
        var log = ChatLog("p1").addPage(pageOf(page(listOf(me("m5", 500)), paneKey = "p1", older = 400)))
        log = log.addPage(pageOf(page(listOf(me("m3", 300)), paneKey = "p1", older = 200)))
        assertEquals(200L, log.older)
        log = log.addPage(pageOf(page(listOf(me("m4", 400)), paneKey = "p1", older = 350)))
        assertEquals(200L, log.older)
    }

    @Test
    fun viewMovesEachFilesCardToTheEndOfItsTurn() {
        var log = ChatLog("p1").addPage(
            pageOf(page(listOf(me("m1", 100), filesItem("f1", 101, "a.ts"), ai("a1", 200), me("m2", 300), ai("a2", 400)), paneKey = "p1")),
        )
        assertEquals(listOf("m1", "f1", "a1", "m2", "a2"), log.items.map { it.id })
        assertEquals(listOf("m1", "a1", "f1", "m2", "a2"), log.view.map { it.id })
        log = log.apply(eventOf(itemsEvent(listOf(filesItem("f2", 301, "b.ts")), paneKey = "p1"))).log
        assertEquals(listOf("m1", "a1", "f1", "m2", "a2", "f2"), log.view.map { it.id })
    }

    @Test
    fun newGenOrResetDropsOldLogAndStaleGenEventMarksStale() {
        var log = ChatLog("p1").addPage(pageOf(page(listOf(me("m1", 1)), paneKey = "p1")))
        val stale = log.apply(eventOf(itemsEvent(listOf(me("z", 2)), paneKey = "p1", gen = "g0")))
        assertFalse(stale.changed)
        assertTrue(stale.log.stale)
        assertEquals(listOf("m1"), stale.log.items.map { it.id })
        log = stale.log
        assertFalse(log.apply(eventOf(itemsEvent(listOf(me("z", 2)), paneKey = "p2"))).changed)

        val reset = log.apply(eventOf(resetEvent("p1", "g2")))
        assertTrue(reset.changed)
        log = reset.log
        assertTrue(log.items.isEmpty())
        assertEquals("g2", log.gen)
        assertTrue(log.stale)

        log = log.addPage(pageOf(page(listOf(me("n1", 20)), paneKey = "p1", gen = "g3", older = 10)))
        assertEquals(listOf("n1"), log.items.map { it.id })
        assertFalse(log.stale)
    }

    @Test
    fun resetToSameGenIsIgnored() {
        val log = ChatLog("p1").addPage(pageOf(page(listOf(me("m1", 1)), paneKey = "p1", gen = "g1")))
        val step = log.apply(eventOf(resetEvent("p1", "g1")))
        assertFalse(step.changed)
        assertEquals(1, step.log.items.size)
    }

    @Test
    fun unknownAndBadEventsAreNull() {
        assertNull(ChatEvent.parse(buildJsonObject { put("t", "chat.future") }))
        assertNull(ChatEvent.parse(JsonPrimitive("nope")))
        assertNull(ChatEvent.parse(buildJsonObject { put("t", "chat.items"); put("paneKey", "a") }))
        assertNull(ChatPage.parse(buildJsonObject { put("paneKey", "a") }))
    }

    @Test
    fun logOfOtherPaneIgnoresPages() {
        val log = ChatLog("p1").addPage(pageOf(page(listOf(me("m1", 1)), paneKey = "other")))
        assertFalse(log.loaded)
        assertTrue(log.items.isEmpty())
    }
}
