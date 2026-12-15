package dev.ccm.orrery.remote.feature.chat.ui

import android.content.Context
import android.content.res.Configuration
import androidx.test.core.app.ApplicationProvider
import dev.ccm.orrery.remote.feature.chat.domain.ChatSys
import dev.ccm.orrery.remote.feature.chat.domain.ChatSysKind
import dev.ccm.orrery.remote.feature.chat.domain.ChatToolCat
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ChatTextsTest {
    private fun res(locale: String) = ApplicationProvider.getApplicationContext<Context>().let { ctx ->
        val config = Configuration(ctx.resources.configuration).apply { setLocale(Locale.forLanguageTag(locale)) }
        ctx.createConfigurationContext(config).resources
    }

    @Test
    fun toolSummaryFollowsLocaleAndCapitalises() {
        assertEquals("Đã sửa 3 lần, chạy 2 lệnh", res("vi").toolSummary(mapOf(ChatToolCat.Edit to 3, ChatToolCat.Run to 2)))
        assertEquals("Read 1 file", res("en").toolSummary(mapOf(ChatToolCat.Read to 1)))
        assertEquals("Tools", res("en").toolSummary(emptyMap()))
    }

    @Test
    fun verbsAndLiveTextFallBackToToolName() {
        val r = res("en")
        assertEquals("Edit", r.toolVerb(ChatToolCat.Edit, "Edit"))
        assertEquals("Zap", r.toolVerb(ChatToolCat.Other, "Zap"))
        assertEquals("Working", r.liveText(null, null))
        assertEquals("Editing a.ts", r.liveText("Edit", "a.ts"))
        assertEquals("mcp_x", r.liveText("mcp_x", null))
    }

    @Test
    fun sysTextAppendsDetailAndWaitLabelMapsKeys() {
        val r = res("en")
        assertEquals("Stopped", r.sysText(ChatSys("s", 1, 0, null, ChatSysKind.Stop)))
        assertEquals("API error: 529", r.sysText(ChatSys("s", 1, 0, null, ChatSysKind.Error, "529")))
        assertEquals("Asking permission", r.waitLabel("permission"))
        assertEquals("Waiting for you", r.waitLabel(null))
        assertEquals("custom", r.waitLabel("custom"))
    }

    @Test
    fun elapsedTextUnits() {
        val r = res("en")
        assertEquals("<1m", r.elapsedText(10_000))
        assertEquals("5m", r.elapsedText(5 * 60_000L))
        assertEquals("2h", r.elapsedText(2 * 3_600_000L))
    }
}
