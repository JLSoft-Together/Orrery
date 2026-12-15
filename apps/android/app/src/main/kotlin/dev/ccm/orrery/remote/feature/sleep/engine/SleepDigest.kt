package dev.ccm.orrery.remote.feature.sleep.engine

import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.feature.sleep.domain.NightSummary
import dev.ccm.orrery.remote.feature.sleep.domain.NightTally
import dev.ccm.orrery.remote.feature.sleep.domain.SleepConfig
import dev.ccm.orrery.remote.feature.sleep.domain.WaitingCount
import dev.ccm.orrery.remote.feature.sleep.domain.ZoneOffsets
import dev.ccm.orrery.remote.feature.sleep.domain.inSleep
import dev.ccm.orrery.remote.feature.sleep.domain.nightEnd
import dev.ccm.orrery.remote.feature.sleep.domain.nightKey
import dev.ccm.orrery.remote.feature.sleep.domain.sleepTallyKinds
import dev.ccm.orrery.remote.feature.sleep.domain.summarizeNight
import kotlin.coroutines.cancellation.CancellationException

const val SLEEP_CONFIG_KEY = "sleep.cfg.v1"
const val SLEEP_TALLY_KEY = "sleep.log.v1"
const val SLEEP_SENT_KEY = "sleep.sent.v1"
const val SLEEP_PAYLOAD_KIND = "sleep"

interface DigestScheduler {
    suspend fun schedule(at: Long, title: String, body: String, payload: String)

    suspend fun cancel()
}

object NoDigestScheduler : DigestScheduler {
    override suspend fun schedule(at: Long, title: String, body: String, payload: String) = Unit

    override suspend fun cancel() = Unit
}

interface DigestTexts {
    val title: String

    fun body(summary: NightSummary): String
}

suspend fun readSleepConfig(kv: SecureKv): SleepConfig = try {
    SleepConfig.decode(kv.read(SLEEP_CONFIG_KEY))
} catch (error: CancellationException) {
    throw error
} catch (error: Exception) {
    SleepConfig()
}

suspend fun writeSleepConfig(kv: SecureKv, config: SleepConfig) = kv.write(SLEEP_CONFIG_KEY, config.encode())

class SleepDigest(
    private val kv: SecureKv,
    private val scheduler: DigestScheduler,
    private val texts: () -> DigestTexts,
    private val waiting: suspend (Long) -> Map<String, WaitingCount>,
    private val now: () -> Long,
    private val zone: ZoneOffsets = ZoneOffsets.Device,
) {
    private suspend fun tally(): NightTally? = try {
        NightTally.decode(kv.read(SLEEP_TALLY_KEY))
    } catch (error: CancellationException) {
        throw error
    } catch (error: Exception) {
        null
    }

    suspend fun note(kind: String) {
        settle()
        val config = readSleepConfig(kv)
        val at = now()
        if (!inSleep(config, at, zone)) return
        if (kind in sleepTallyKinds) {
            val end = nightEnd(config, at, zone)
            var current = tally()
            if (current == null || current.end != end) current = NightTally(nightKey(end, zone), end)
            if (!safely { kv.write(SLEEP_TALLY_KEY, current.add(kind).encode()) }) return
        }
        refresh()
    }

    suspend fun settle() {
        val current = tally() ?: return
        if (current.end > now()) return
        safely {
            kv.write(SLEEP_SENT_KEY, current.key)
            kv.delete(SLEEP_TALLY_KEY)
        }
    }

    suspend fun pending(): NightSummary? {
        val config = readSleepConfig(kv)
        if (!config.enabled) return null
        val at = now()
        val current = tally()
        val end = when {
            current != null && current.end > at -> current.end
            inSleep(config, at, zone) -> nightEnd(config, at, zone)
            else -> return null
        }
        val sent = try {
            kv.read(SLEEP_SENT_KEY)
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            null
        }
        if (sent == nightKey(end, zone)) return null
        val summary = summarizeNight(config, end, current, waiting(at))
        return summary.takeUnless { it.isEmpty }
    }

    suspend fun refresh() {
        settle()
        val config = readSleepConfig(kv)
        val summary = pending()
        if (summary == null) {
            cancelAlarm()
            return
        }
        val at = now()
        val current = tally()
        val end = if (current != null && current.end > at) current.end else nightEnd(config, at, zone)
        val strings = texts()
        safely { scheduler.schedule(end, strings.title, strings.body(summary), "{\"k\":\"$SLEEP_PAYLOAD_KIND\"}") }
    }

    suspend fun clear() {
        if (!safely { kv.delete(SLEEP_TALLY_KEY) }) return
        cancelAlarm()
    }

    private suspend fun cancelAlarm() {
        safely { scheduler.cancel() }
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
