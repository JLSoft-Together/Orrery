package dev.ccm.orrery.remote.feature.push.engine

import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.feature.push.domain.PUSH_SEAL_OK_KEY
import dev.ccm.orrery.remote.feature.push.domain.PushArrival
import dev.ccm.orrery.remote.feature.push.domain.PushKeys
import dev.ccm.orrery.remote.feature.push.domain.PushNotice
import dev.ccm.orrery.remote.feature.push.domain.PushNotifier
import dev.ccm.orrery.remote.feature.push.domain.PushTexts
import dev.ccm.orrery.remote.feature.push.domain.SealOpener
import dev.ccm.orrery.remote.feature.push.domain.WaitingUpdate
import dev.ccm.orrery.remote.feature.push.domain.fixedPushNotice
import dev.ccm.orrery.remote.feature.push.domain.isClearPush
import dev.ccm.orrery.remote.feature.push.domain.isForcedKind
import dev.ccm.orrery.remote.feature.push.domain.parseWaiting
import dev.ccm.orrery.remote.feature.push.domain.pushMachinePattern
import dev.ccm.orrery.remote.feature.push.domain.pushKind
import dev.ccm.orrery.remote.feature.push.domain.pushNotice
import dev.ccm.orrery.remote.feature.push.domain.shouldShowPush
import kotlin.coroutines.cancellation.CancellationException

class PushInbox(
    private val kv: SecureKv,
    private val keys: PushKeys,
    private val opener: SealOpener,
    private val texts: () -> PushTexts,
    private val notifier: PushNotifier,
    private val now: () -> Long,
    private val foreground: () -> Boolean,
    private val sessionOpen: (String?) -> Boolean = { false },
    private val waiting: WaitingSink = NoWaitingSink,
    private val paused: suspend () -> Boolean = { readPausedUntil(kv, now()) != null },
    private val onRecorded: () -> Unit = {},
    private val onKind: suspend (String) -> Unit = {},
    private val quietOf: suspend (String, Long) -> Boolean = { _, _ -> false },
) {
    suspend fun handle(arrival: PushArrival): PushNotice? {
        val data = arrival.data
        val strings = texts()
        val at = now()
        var update = parseWaiting(data)
        var notice: PushNotice? = null
        if (update != null && update.count > 0 && update.labels.isEmpty() && data["e"] != null) {
            val opened = open(data, strings)
            notice = opened
            if (opened.labels.isNotEmpty()) update = WaitingUpdate(update.count, opened.labels)
        }
        if (update != null) {
            if (recordPushedWaiting(kv, data, at)) onRecorded()
            safely { waiting.apply(update.count, update.labels, at) }
        }
        safely { onKind(pushKind(data["k"])) }
        if (isClearPush(data)) {
            val machine = data["m"]
            if (machine != null && pushMachinePattern.matches(machine)) safely { notifier.clearMachine(machine) }
            return null
        }
        val background = !foreground()
        if (background && arrival.shown && (data["k"] != "running")) return null
        val forced = isForcedKind(data["k"])
        if (!forced && paused()) return null
        val show = forced || shouldShowPush(background, arrival.shown, resumed = !background, sessionOpen = sessionOpen(data["m"]))
        if (!show) return null
        val kind = pushKind(data["k"])
        val quiet = try { quietOf(kind, at) } catch (error: CancellationException) { throw error } catch (error: Exception) { false }
        val chosen = (notice ?: open(data, strings)).copy(quiet = quiet)
        val candidates = if (chosen.sealed) listOf(chosen, fixedPushNotice(data, strings).copy(quiet = quiet)) else listOf(chosen)
        for (candidate in candidates) {
            val ok = safely { notifier.show(candidate) }
            if (ok) {
                if (candidate.sealed) mark(true)
                return candidate
            }
        }
        mark(false)
        return null
    }

    private suspend fun open(data: Map<String, String>, strings: PushTexts): PushNotice = try {
        pushNotice(data, keys, opener, strings)
    } catch (error: CancellationException) {
        throw error
    } catch (error: Exception) {
        fixedPushNotice(data, strings)
    }

    private suspend fun mark(ok: Boolean) {
        safely { kv.write(PUSH_SEAL_OK_KEY, if (ok) "on" else "off") }
    }

    private suspend fun safely(block: suspend () -> Unit): Boolean = try {
        block()
        true
    } catch (error: CancellationException) {
        throw error
    } catch (error: Exception) {
        false
    }
}
