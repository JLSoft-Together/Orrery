package dev.ccm.orrery.remote.remote.command

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class RemoteMenuTest {
    private fun parse(text: String) = RemoteMenu.parse(Json.parseToJsonElement(text))

    private val menu = parse(
        """{"sig":"s1","kind":"permission","question":"Run?","since":1700,"numbered":true,"items":[
            {"index":1,"label":"Yes","selected":true},
            {"index":2,"label":"Yes, always"},
            {"index":3,"label":"Other","other":true},
            {"index":4,"label":"Submit","submit":true},
            {"index":5,"label":"Box","checked":false},
            {"index":0,"label":"bad"},
            {"index":13,"label":"bad"},
            {"index":6}
        ]}""",
    )!!

    @Test
    fun parsesLikeFlutter() {
        assertEquals("s1", menu.sig)
        assertEquals(RemoteMenuKind.Permission, menu.kind)
        assertEquals("Run?", menu.question)
        assertEquals(1700L, menu.sinceMillis)
        assertTrue(menu.numbered)
        assertFalse(menu.confident)
        assertEquals(listOf(1, 2, 3, 4, 5), menu.items.map { it.index })
        assertEquals(listOf(1, 2, 4, 5), menu.answerable.map { it.index })
        assertTrue(menu.items[0].selected)
        assertEquals(false, menu.items[4].checked)
    }

    @Test
    fun rejectsMissingSigOrItems() {
        assertNull(parse("""{"sig":"","items":[{"index":1,"label":"a"}]}"""))
        assertNull(parse("""{"sig":"x","items":[]}"""))
        assertNull(parse("""{"items":[{"index":1,"label":"a"}]}"""))
        assertNull(RemoteMenu.parse(JsonPrimitive("x")))
        assertEquals(RemoteMenuKind.Unknown, parse("""{"sig":"x","kind":"new","items":[{"index":1,"label":"a"}]}""")!!.kind)
        assertNull(parse("""{"sig":"x","since":0,"items":[{"index":1,"label":"a"}]}""")!!.sinceMillis)
    }

    @Test
    fun itemsAreCappedAtTwelve() {
        val items = (1..20).joinToString(",") { """{"index":${(it - 1) % 12 + 1},"label":"$it"}""" }
        assertEquals(MENU_ITEMS_MAX, parse("""{"sig":"x","items":[$items]}""")!!.items.size)
    }

    @Test
    fun menuItemForOnlyReturnsPlainChoicesOfTheLiveSig() {
        assertEquals("Yes", menuItemFor(menu, "s1", 1)?.label)
        assertNull(menuItemFor(menu, "old", 1))
        assertNull(menuItemFor(null, "s1", 1))
        assertNull(menuItemFor(menu, "s1", 3))
        assertNull(menuItemFor(menu, "s1", 4))
        assertNull(menuItemFor(menu, "s1", 5))
        assertNull(menuItemFor(menu, "s1", 9))
    }

    @Test
    fun staleErrors() {
        assertTrue(isStaleMenuError("stale"))
        assertTrue(isStaleMenuError("busy"))
        assertFalse(isStaleMenuError("denied"))
    }
}
