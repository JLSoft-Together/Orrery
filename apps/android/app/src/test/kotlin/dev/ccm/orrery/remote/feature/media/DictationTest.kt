package dev.ccm.orrery.remote.feature.media

import dev.ccm.orrery.remote.feature.media.domain.Dictation
import dev.ccm.orrery.remote.feature.media.domain.DictationFail
import dev.ccm.orrery.remote.feature.media.domain.MediaPrefs
import dev.ccm.orrery.remote.feature.media.domain.joinDictated
import dev.ccm.orrery.remote.feature.media.domain.speechLanguage
import dev.ccm.orrery.remote.feature.media.domain.speechLocaleFor
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.async
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class DictationTest {
    private class Run(val fail: DictationFail?, val texts: List<String>, val asked: Int)

    private suspend fun run(engine: FakeSpeechEngine, prefs: MediaPrefs, answer: Boolean = true, askedBefore: Int = 0): Run {
        val texts = mutableListOf<String>()
        var asked = askedBefore
        val fail = Dictation(engine, prefs).start("vi_VN", askOnline = { asked++; answer }, onText = { w, _ -> texts += w })
        return Run(fail, texts, asked)
    }

    @Test
    fun aRefusedMicrophoneReportsDeniedAndNeverListens() = runTest {
        val engine = FakeSpeechEngine().apply {
            initOk = false
            permission = false
        }
        assertEquals(DictationFail.Denied, run(engine, memPrefs()).fail)
        assertEquals(0, engine.listens)
    }

    @Test
    fun noRecognizerAtAllReportsUnavailable() = runTest {
        assertEquals(DictationFail.Unavailable, run(FakeSpeechEngine().apply { initOk = false }, memPrefs()).fail)
    }

    @Test
    fun anOfflinePackListensOnDeviceWithoutAsking() = runTest {
        val engine = FakeSpeechEngine().apply { offline = true }
        val out = run(engine, memPrefs())
        assertNull(out.fail)
        assertEquals(0, out.asked)
        assertTrue(engine.lastOnDevice)
        engine.result!!("xin chao", false)
    }

    @Test
    fun withoutAPackItAsksOnceRemembersYesAndNeverAsksAgain() = runTest {
        val prefs = memPrefs()
        val first = run(FakeSpeechEngine(), prefs)
        assertNull(first.fail)
        val engine = FakeSpeechEngine()
        val second = run(engine, prefs, askedBefore = first.asked)
        assertNull(second.fail)
        assertEquals(1, second.asked)
        assertFalse(engine.lastOnDevice)
    }

    @Test
    fun sayingNoKeepsTheMicrophoneOffAndAsksAgainNextTime() = runTest {
        val prefs = memPrefs()
        val engine = FakeSpeechEngine()
        val first = run(engine, prefs, answer = false)
        assertEquals(DictationFail.OnlineRefused, first.fail)
        assertEquals(0, engine.listens)
        assertEquals(2, run(FakeSpeechEngine(), prefs, answer = false, askedBefore = first.asked).asked)
    }

    @Test
    fun anEngineThatThrowsReportsFailedAndCanStartAgain() = runTest {
        val engine = FakeSpeechEngine().apply {
            offline = true
            throwOnListen = true
        }
        val dictation = Dictation(engine, memPrefs())
        suspend fun go() = dictation.start("en_US", askOnline = { true }, onText = { _, _ -> })
        assertEquals(DictationFail.Failed, go())
        engine.throwOnListen = false
        assertNull(go())
        assertTrue(dictation.listening)
        dictation.stop()
        assertFalse(dictation.listening)
    }

    @Test
    fun cancelWhileTheOnlineQuestionIsOpenNeverStartsListening() = runTest {
        val engine = FakeSpeechEngine()
        val dictation = Dictation(engine, memPrefs())
        val gate = CompletableDeferred<Boolean>()
        val pending = async(StandardTestDispatcher(testScheduler)) {
            dictation.start("vi_VN", askOnline = { gate.await() }, onText = { _, _ -> })
        }
        runCurrent()
        dictation.cancel()
        gate.complete(true)
        runCurrent()
        assertNull(pending.await())
        assertEquals(0, engine.listens)
        assertFalse(dictation.listening)
    }

    @Test
    fun stoppingEndsOnceAndCallsOnEnd() = runTest {
        val engine = FakeSpeechEngine().apply { offline = true }
        val dictation = Dictation(engine, memPrefs())
        var ends = 0
        dictation.start("en_US", askOnline = { true }, onText = { _, _ -> }, onEnd = { ends++ })
        dictation.stop()
        dictation.stop()
        assertEquals(1, ends)
        assertEquals(1, engine.stops)
    }

    @Test
    fun joinsDictatedWordsAfterTheExistingDraft() {
        assertEquals("hello", joinDictated("", "hello"))
        assertEquals("fix the bug", joinDictated("fix", "the bug"))
        assertEquals("fix the bug", joinDictated("fix ", "the bug"))
        assertEquals("fix", joinDictated("fix", "  "))
        assertEquals("vi_VN", speechLocaleFor("vi"))
        assertEquals("fr", speechLocaleFor("fr"))
        assertEquals("vi", speechLanguage("vi_VN"))
        assertEquals("en", speechLanguage("en-US"))
    }
}
