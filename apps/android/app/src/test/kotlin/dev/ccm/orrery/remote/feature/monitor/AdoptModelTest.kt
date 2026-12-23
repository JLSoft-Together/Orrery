package dev.ccm.orrery.remote.feature.monitor

import dev.ccm.orrery.remote.feature.monitor.domain.AdoptFlowInfo
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptOffer
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptPlan
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptReason
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptReply
import dev.ccm.orrery.remote.feature.monitor.domain.adoptReplyOf
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptStage
import dev.ccm.orrery.remote.feature.monitor.domain.adoptCancelFields
import dev.ccm.orrery.remote.feature.monitor.domain.adoptConfirmFields
import dev.ccm.orrery.remote.feature.monitor.domain.adoptListFields
import dev.ccm.orrery.remote.feature.monitor.domain.adoptReasonOf
import dev.ccm.orrery.remote.feature.monitor.domain.adoptStartFields
import dev.ccm.orrery.remote.feature.monitor.domain.adoptWaitFields
import dev.ccm.orrery.remote.feature.monitor.domain.canAdopt
import dev.ccm.orrery.remote.feature.monitor.domain.parseAdoptPlan
import dev.ccm.orrery.remote.feature.monitor.domain.parseAdoptStage
import dev.ccm.orrery.remote.feature.monitor.domain.parseExternalIds
import dev.ccm.orrery.remote.feature.monitor.domain.terminalSignature
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class AdoptModelTest {
    @Test
    fun buttonVisibleOnlyForChatAndFull() {
        assertFalse(canAdopt(DeviceRole.View))
        assertTrue(canAdopt(DeviceRole.Chat))
        assertTrue(canAdopt(DeviceRole.Full))
    }

    @Test
    fun requestPayloadsMatchTheContract() {
        assertEquals(json("""{"op":"list"}"""), adoptListFields())
        assertEquals(json("""{"op":"start","terminalId":"t1"}"""), adoptStartFields("t1"))
        assertEquals(json("""{"op":"confirm","terminalId":"t1","stamp":123}"""), adoptConfirmFields("t1", JsonPrimitive(123)))
        assertEquals(json("""{"op":"confirm","terminalId":"t1"}"""), adoptConfirmFields("t1", null))
        assertEquals(json("""{"op":"confirm","terminalId":"t1"}"""), adoptConfirmFields("t1", JsonNull))
        assertEquals(json("""{"op":"cancel","flow":"f1"}"""), adoptCancelFields("f1", "t1"))
        assertEquals(json("""{"op":"cancel","terminalId":"t1"}"""), adoptCancelFields(null, "t1"))
        assertEquals(json("""{"op":"wait","flow":"f1","ms":5000}"""), adoptWaitFields("f1", 5000))
        assertEquals(json("""{"op":"wait","flow":"f1","ms":8000}"""), adoptWaitFields("f1"))
    }

    @Test
    fun parsesExternalIdsPlanAndStage() {
        assertEquals(setOf("a", "b"), parseExternalIds(json("""{"ok":true,"external":["a","",3,"b"]}""")))
        assertTrue(parseExternalIds(json("""{"ok":true}""")).isEmpty())
        assertEquals(AdoptPlan.Asking, parseAdoptPlan(JsonPrimitive("asking")))
        assertNull(parseAdoptPlan(JsonPrimitive("x")))
        assertEquals(AdoptStage.Stopping, parseAdoptStage(JsonPrimitive("stopping")))
        assertEquals(AdoptStage.Unknown, parseAdoptStage(JsonPrimitive("zzz")))
        assertTrue(AdoptStage.Open.isFinal)
        assertFalse(AdoptStage.Waiting.isFinal)
        val offer = AdoptOffer.parse(json("""{"plan":"busy","terminalId":"t1","title":"Fix","stamp":"S"}"""), "fallback")
        assertEquals(AdoptPlan.Busy, offer?.plan)
        assertEquals(JsonPrimitive("S"), offer?.stamp)
        assertEquals("Fix", offer?.title)
        assertEquals(false, offer?.fresh)
        assertEquals(true, AdoptOffer.parse(json("""{"plan":"idle","fresh":true}"""), "t")?.fresh)
        assertNull(AdoptOffer.parse(json("""{"plan":"nope"}"""), "t"))
        assertEquals("t", AdoptOffer.parse(json("""{"plan":"gone"}"""), "t")?.title)
        val flow = AdoptFlowInfo.parse(json("""{"flow":"f1","stage":"failed","reason":"newTurn"}"""))
        assertEquals(AdoptStage.Failed, flow?.stage)
        assertEquals("newTurn", flow?.reason)
        assertNull(AdoptFlowInfo.parse(json("""{"stage":"open"}""")))
    }

    @Test
    fun theRemoteEnvelopeIsUnwrappedBeforeParsing() {
        val list = adoptReplyOf(json("""{"re":"c1","ok":true,"data":{"ok":true,"external":["t1"]}}"""))
        assertEquals(setOf("t1"), parseExternalIds((list as AdoptReply.Ok).body))
        val plan = adoptReplyOf(json("""{"re":"c2","ok":true,"data":{"ok":true,"plan":"idle","terminalId":"t1"}}"""))
        assertEquals(AdoptPlan.Idle, AdoptOffer.parse((plan as AdoptReply.Ok).body, "t1")?.plan)
        assertEquals(AdoptReply.Err("self"), adoptReplyOf(json("""{"re":"c3","ok":true,"data":{"ok":false,"error":"self"}}""")))
        assertEquals(setOf("x"), parseExternalIds((adoptReplyOf(json("""{"ok":true,"external":["x"]}""")) as AdoptReply.Ok).body))
    }

    @Test
    fun reasonCodesGroupLikeTheDesktop() {
        assertEquals(AdoptReason.InPane, adoptReasonOf("inPane"))
        assertEquals(AdoptReason.Changed, adoptReasonOf("pid"))
        assertEquals(AdoptReason.Changed, adoptReasonOf("notFound"))
        assertEquals(AdoptReason.NoResume, adoptReasonOf("noSession"))
        assertEquals(AdoptReason.NewTurn, adoptReasonOf("newTurn"))
        assertEquals(AdoptReason.Stuck, adoptReasonOf("stuck"))
        assertEquals(AdoptReason.Denied, adoptReasonOf("denied"))
        assertEquals(AdoptReason.Offline, adoptReasonOf("offline"))
        assertEquals(AdoptReason.Internal, adoptReasonOf(null))
        assertEquals(AdoptReason.Internal, adoptReasonOf("weird"))
    }

    @Test
    fun signatureFollowsTerminalIdsAndStatus() {
        val a = terminalSignature(json("""{"terminals":[{"id":"t1","status":"idle"},{"id":"t2","status":"working"},{"title":"x"}]}"""))
        assertEquals("t1:idle,t2:working", a)
        assertEquals("", terminalSignature(null))
    }
}
