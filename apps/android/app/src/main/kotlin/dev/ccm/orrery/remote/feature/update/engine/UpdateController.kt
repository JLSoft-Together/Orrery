package dev.ccm.orrery.remote.feature.update.engine

import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.feature.update.domain.InstallMark
import dev.ccm.orrery.remote.feature.update.domain.ReleaseInfo
import dev.ccm.orrery.remote.feature.update.domain.UPDATE_DISMISSED_KEY
import dev.ccm.orrery.remote.feature.update.domain.UPDATE_FOUND_KEY
import dev.ccm.orrery.remote.feature.update.domain.UPDATE_INSTALLED_KEY
import dev.ccm.orrery.remote.feature.update.domain.UPDATE_PENDING_KEY
import dev.ccm.orrery.remote.feature.update.domain.effectiveVersion
import dev.ccm.orrery.remote.feature.update.domain.isNewerVersion
import dev.ccm.orrery.remote.feature.update.domain.releaseFromJson
import dev.ccm.orrery.remote.feature.update.domain.releaseToJsonString
import dev.ccm.orrery.remote.feature.update.domain.settleMarks
import dev.ccm.orrery.remote.feature.update.domain.shouldCheck
import dev.ccm.orrery.remote.feature.update.domain.updateCheckKey
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.sync.Mutex

enum class UpdatePhase { Idle, Checking, UpToDate, Available, Offline, Failed }

sealed interface FeedResult {
    data class Found(val release: ReleaseInfo?) : FeedResult

    data class Failure(val offline: Boolean) : FeedResult
}

fun interface ReleaseFeed {
    suspend fun latest(): FeedResult
}

data class AppBuild(val version: String, val updateTimeMillis: Long?)

data class UpdateState(
    val phase: UpdatePhase = UpdatePhase.Idle,
    val current: String = "",
    val effective: String = "",
    val release: ReleaseInfo? = null,
    val dismissed: String? = null,
) {
    val checking: Boolean get() = phase == UpdatePhase.Checking
    val hasUpdate: Boolean get() = phase == UpdatePhase.Available && release != null
    val showBanner: Boolean get() = hasUpdate && dismissed != release!!.version
}

class UpdateController(
    private val kv: SecureKv,
    private val feed: ReleaseFeed,
    private val build: suspend () -> AppBuild,
    private val now: () -> Long,
) {
    private val mutable = MutableStateFlow(UpdateState())
    private val running = Mutex()

    val state: StateFlow<UpdateState> = mutable.asStateFlow()

    private suspend fun read(key: String): String? = try {
        kv.read(key)
    } catch (error: CancellationException) {
        throw error
    } catch (error: Exception) {
        null
    }

    private suspend fun write(key: String, value: String?) {
        try {
            if (value == null) kv.delete(key) else kv.write(key, value)
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            return
        }
    }

    private suspend fun prepare(info: AppBuild): String {
        val marks = settleMarks(
            installed = InstallMark.decode(read(UPDATE_INSTALLED_KEY)),
            pending = InstallMark.decode(read(UPDATE_PENDING_KEY)),
            updateTime = info.updateTimeMillis,
            now = now(),
        )
        write(UPDATE_INSTALLED_KEY, marks.installed?.encode())
        write(UPDATE_PENDING_KEY, marks.pending?.encode())
        val effective = effectiveVersion(info.version, marks.installed?.version)
        val dismissed = read(UPDATE_DISMISSED_KEY)
        val found = releaseFromJson(read(UPDATE_FOUND_KEY))
        val fresh = found != null && isNewerVersion(found.version, effective)
        if (found != null && !fresh) write(UPDATE_FOUND_KEY, null)
        mutable.update {
            it.copy(
                current = info.version,
                effective = effective,
                dismissed = dismissed,
                phase = if (fresh) UpdatePhase.Available else it.phase,
                release = if (fresh) found else null,
            )
        }
        return effective
    }

    suspend fun checkOnLaunch() {
        val info = build()
        if (info.version.isEmpty()) return
        prepare(info)
        val last = read(updateCheckKey(info.version))?.toLongOrNull()
        if (!shouldCheck(now(), last)) return
        check(info.version, quiet = true)
    }

    suspend fun checkNow() {
        val info = build()
        if (mutable.value.effective.isEmpty()) prepare(info)
        check(info.version, quiet = false)
    }

    private suspend fun check(current: String, quiet: Boolean) {
        if (!running.tryLock()) return
        try {
            val before = mutable.value
            if (!quiet) mutable.update { it.copy(phase = UpdatePhase.Checking, release = null) }
            when (val result = feed.latest()) {
                is FeedResult.Failure -> mutable.value = if (quiet) before else mutable.value.copy(phase = if (result.offline) UpdatePhase.Offline else UpdatePhase.Failed)
                is FeedResult.Found -> {
                    if (current.isNotEmpty()) write(updateCheckKey(current), now().toString())
                    val release = result.release
                    val newer = release != null && isNewerVersion(release.version, mutable.value.effective)
                    write(UPDATE_FOUND_KEY, if (newer) releaseToJsonString(release!!) else null)
                    mutable.update {
                        if (newer) it.copy(phase = UpdatePhase.Available, release = release) else it.copy(phase = UpdatePhase.UpToDate, release = null)
                    }
                }
            }
        } finally {
            running.unlock()
        }
    }

    suspend fun markInstalling(release: ReleaseInfo) {
        val sha = release.apk?.sha256 ?: return
        write(UPDATE_PENDING_KEY, InstallMark(release.version, sha, now()).encode())
    }

    suspend fun dismiss() {
        val release = mutable.value.release ?: return
        mutable.update { it.copy(dismissed = release.version) }
        write(UPDATE_DISMISSED_KEY, release.version)
    }
}
