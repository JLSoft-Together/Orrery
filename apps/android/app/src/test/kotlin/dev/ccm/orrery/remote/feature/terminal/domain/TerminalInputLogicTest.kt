package dev.ccm.orrery.remote.feature.terminal.domain

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class TerminalInputLogicTest {
    @Test
    fun stickyCyclesOffOnceLocked() {
        var m = StickyMods()
        m = m.toggleCtrl()
        assertEquals(ModState.Once, m.ctrl)
        m = m.toggleCtrl()
        assertEquals(ModState.Locked, m.ctrl)
        m = m.toggleCtrl()
        assertEquals(ModState.Off, m.ctrl)
        assertFalse(m.any)
    }

    @Test
    fun onceIsUsedUpLockedStays() {
        val once = StickyMods().toggleCtrl()
        val a = once.apply("c")
        assertEquals("\u0003", a.text)
        assertEquals(ModState.Off, a.mods.ctrl)
        val locked = StickyMods().toggleCtrl().toggleCtrl()
        val b = locked.apply("d")
        assertEquals("\u0004", b.text)
        assertEquals(ModState.Locked, b.mods.ctrl)
    }

    @Test
    fun altPrefixesEscAndCombinesWithCtrl() {
        assertEquals("\u001bx", StickyMods().toggleAlt().apply("x").text)
        assertEquals("\u001b\u0001", StickyMods().toggleAlt().toggleCtrl().apply("a").text)
    }

    @Test
    fun multiCharAndControlInputPassThrough() {
        val m = StickyMods().toggleCtrl()
        val paste = m.apply("ls -la")
        assertEquals("ls -la", paste.text)
        assertEquals(m, paste.mods)
        assertEquals("\r", m.apply("\r").text)
        assertEquals(ModState.Once, m.apply("\r").mods.ctrl)
    }

    @Test
    fun controlCharTable() {
        assertEquals("\u0000", StickyMods.controlChar(" "))
        assertEquals("\u0000", StickyMods.controlChar("@"))
        assertEquals("\u0000", StickyMods.controlChar("2"))
        assertEquals("\u007f", StickyMods.controlChar("?"))
        assertEquals("\u001b", StickyMods.controlChar("["))
        assertEquals("\u0003", StickyMods.controlChar("C"))
        assertEquals("é", StickyMods.controlChar("é"))
    }

    @Test
    fun takeReportsAndClearsOnce() {
        val t = StickyMods().toggleCtrl().toggleAlt().toggleAlt().take()
        assertTrue(t.ctrl)
        assertTrue(t.alt)
        assertEquals(ModState.Off, t.mods.ctrl)
        assertEquals(ModState.Locked, t.mods.alt)
        assertEquals(StickyMods(), t.mods.reset())
    }

    @Test
    fun extraKeySequencesMatchFlutter() {
        fun enc(k: ExtraKey) = TerminalKeys.encode(k.key!!, k.shift, k.ctrl)
        assertEquals("\u001b", enc(ExtraKey.Esc))
        assertEquals("\t", enc(ExtraKey.Tab))
        assertEquals("\u001b[Z", enc(ExtraKey.ShiftTab))
        assertEquals("\u0003", enc(ExtraKey.CtrlC))
        assertEquals("\u001b[A", enc(ExtraKey.Up))
        assertEquals("\u001b[B", enc(ExtraKey.Down))
        assertEquals("\u001b[D", enc(ExtraKey.Left))
        assertEquals("\u001b[C", enc(ExtraKey.Right))
        assertEquals("\r", enc(ExtraKey.Enter))
    }

    @Test
    fun arrowsFollowCursorModeAndModifiers() {
        assertEquals("\u001bOA", TerminalKeys.encode(TermKey.Up, appCursor = true))
        assertEquals("\u001b[1;5A", TerminalKeys.encode(TermKey.Up, ctrl = true, appCursor = true))
        assertEquals("\u001b[1;3D", TerminalKeys.encode(TermKey.Left, alt = true))
        assertEquals("\u001b\u001b", TerminalKeys.encode(TermKey.Escape, alt = true))
        assertEquals("\u001b[5~", TerminalKeys.encode(TermKey.PageUp))
    }

    @Test
    fun pasteWrapsOnlyInBracketedMode() {
        assertEquals("xin chào", TerminalKeys.paste("xin chào", false))
        assertEquals("\u001b[200~a\nb\u001b[201~", TerminalKeys.paste("a\nb", true))
    }

    @Test
    fun imeDiffSendsCommittedTextAndBackspaces() {
        assertNull(ImeDiff.bytesFor("  việ", composing = true))
        assertNull(ImeDiff.bytesFor(ImeDiff.SENTINEL, composing = false))
        assertEquals("việt", ImeDiff.bytesFor("  việt", composing = false))
        assertEquals("\u007f", ImeDiff.bytesFor(" ", composing = false))
        assertEquals("\u007fâ", ImeDiff.bytesFor(" â", composing = false))
        assertEquals("\u007f\u007f", ImeDiff.bytesFor("", composing = false))
        assertEquals("ls\r", ImeDiff.bytesFor("  ls\n", composing = false))
    }

    @Test
    fun runningBufferDiffSurvivesFastCommitsAndComposition() {
        val typed = StringBuilder()
        var base = ImeDiff.SENTINEL
        fun feed(text: String, composing: Boolean = false) {
            val out = ImeDiff.diff(base, text, composing) ?: return
            for (ch in out) if (ch == '\u007f') { if (typed.isNotEmpty()) typed.setLength(typed.offsetByCodePoints(typed.length, -1)) } else typed.append(ch)
            base = if (ImeDiff.needsReset(text)) ImeDiff.SENTINEL else text
        }
        feed("  v")
        feed("  vi")
        feed("  viê", composing = true)
        feed("  việ", composing = true)
        feed("  việt ")
        feed("  việt")
        feed("  việt 😀")
        feed("  việt ")
        assertEquals("việt ", typed.toString())
        feed(" ")
        assertEquals("", typed.toString())
        assertEquals(ImeDiff.SENTINEL, base)
        assertTrue(ImeDiff.needsReset("x".repeat(ImeDiff.MAX_BUFFER + 1)))
    }

    @Test
    fun telexSequenceThroughDeleteAndCommitBuildsTheWord() {
        val typed = StringBuilder()
        fun feed(text: String) {
            val out = ImeDiff.bytesFor(text, false) ?: return
            for (ch in out) if (ch == '\u007f') typed.setLength(typed.length - 1) else typed.append(ch)
        }
        feed("  v")
        feed("  i")
        feed("  e")
        feed(" ê")
        feed(" ệ")
        feed("  t")
        assertEquals("việt", typed.toString())
    }

    @Test
    fun keysLayoutKeepsArrowsWhole() {
        for (w in listOf(320f, 360f, 412f)) {
            val layout = ExtraKeysLayout.of(w)
            val used = ExtraKeysLayout.SIDE * 2 + layout.listWidth + (if (layout.more) ExtraKeysLayout.MORE_WIDTH else 0f) + ExtraKeysLayout.fixedWidth
            assertTrue("$w used $used", used <= w + 0.01f)
            assertTrue(layout.listWidth >= ExtraKeysLayout.widthOf(ExtraKey.Esc))
        }
        assertFalse(ExtraKeysLayout.of(900f).more)
        assertEquals(44f, ExtraKeysLayout.widthOf(ExtraKey.Esc))
        assertEquals(90f, ExtraKeysLayout.widthOf(ExtraKey.ShiftTab))
    }

    @Test
    fun zoomFitAndSaveRules() {
        val fit = TerminalZoom.fitFont(180, 360f) { it * 0.6f }
        assertTrue(180 * fit * 0.6f <= 360f - 8f + 0.01f)
        assertTrue(180 * fit * 0.6f > (360f - 8f) * 0.9f)
        assertEquals(TerminalZoom.MAX_FIT_FONT, TerminalZoom.fitFont(10, 400f) { it * 0.6f })
        assertEquals(TerminalZoom.MIN_FONT, TerminalZoom.fitFont(0, 400f) { it * 0.6f })
        assertNull(TerminalZoom.toSave(null, 6f))
        assertNull(TerminalZoom.toSave(6.03f, 6f))
        assertEquals(9f, TerminalZoom.toSave(9f, 6f))
        assertEquals(TerminalZoom.USER_MAX_FONT, TerminalZoom.toSave(500f, 6f))
        assertEquals(6f, TerminalZoom.effective(2f, 6f))
    }

    @Test
    fun keysFitNeedsRoom() {
        assertTrue(TerminalZoom.keysFit(740f, typing = false, fontScale = 1f))
        assertFalse(TerminalZoom.keysFit(500f, typing = false, fontScale = 1f))
        assertTrue(TerminalZoom.keysFit(400f, typing = true, fontScale = 1f))
        assertFalse(TerminalZoom.keysFit(740f, typing = false, fontScale = 1.5f))
    }
}
