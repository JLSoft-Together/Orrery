package dev.ccm.orrery.remote.feature.viewers.domain

import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

class ViewerReplyTest {
    @Test
    fun dataReplyIsDone() {
        val reply = parseViewerReply(buildJsonObject { put("data", buildJsonObject { put("x", 1) }) })
        assertTrue(reply is ViewerReply.Done)
        assertEquals(JsonPrimitive(1), (reply as ViewerReply.Done).map["x"])
    }

    @Test
    fun confirmMeansPending() {
        assertEquals(ViewerReply.Pending, parseViewerReply(buildJsonObject { put("confirm", "cid1") }))
    }

    @Test
    fun cancelledWins() {
        assertEquals(ViewerReply.Cancelled, parseViewerReply(buildJsonObject { put("cancelled", true) }))
    }

    @Test
    fun missingDataIsDenied() {
        try {
            parseViewerReply(buildJsonObject { put("ok", true) })
            fail()
        } catch (error: ViewerFailure) {
            assertEquals("denied", error.code)
            assertFalse(error.fromData)
        }
    }

    @Test
    fun okFalseCarriesCodeAndDetail() {
        try {
            parseViewerReply(buildJsonObject { put("data", buildJsonObject { put("ok", false); put("error", "conflict"); put("detail", "x") }) })
            fail()
        } catch (error: ViewerFailure) {
            assertEquals("conflict", error.code)
            assertEquals("x", error.detail)
            assertTrue(error.fromData)
        }
    }

    @Test
    fun okFalseWithoutErrorIsFailed() {
        try {
            parseViewerReply(buildJsonObject { put("data", buildJsonObject { put("ok", false) }) })
            fail()
        } catch (error: ViewerFailure) {
            assertEquals("failed", error.code)
        }
    }
}
