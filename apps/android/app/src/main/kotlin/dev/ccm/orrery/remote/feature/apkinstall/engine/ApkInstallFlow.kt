package dev.ccm.orrery.remote.feature.apkinstall.engine

import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkError
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkFailure
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkInstallState
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkOffer
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkPhase
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkRoute
import dev.ccm.orrery.remote.feature.apkinstall.domain.expiredStatuses
import java.io.File
import java.io.IOException
import java.security.MessageDigest
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

const val APK_IDLE_TIMEOUT_MILLIS = 15_000L
const val APK_EXPIRY_GRACE_MILLIS = 2 * 60_000L
const val APK_SPACE_MARGIN = 16L * 1024 * 1024
const val APK_FILE_PREFIX = "offer-"

class ApkResponse(val status: Int, val length: Long?, val body: suspend ((ByteArray) -> Boolean) -> Unit)

interface ApkSource {
    suspend fun open(url: String): ApkResponse

    fun close()
}

interface ApkRelay {
    suspend fun open(ticket: String, size: Long): ApkResponse

    fun close()
}

enum class InstallStart { Started, NotAllowed, Failed }

interface ApkInstaller {
    fun canInstall(): Boolean

    fun openSettings()

    fun freeBytes(dir: File): Long?

    suspend fun install(file: File): InstallStart
}

fun cleanApkDir(dir: File, olderThanMillis: Long? = null, now: Long = System.currentTimeMillis()) {
    val files = dir.listFiles() ?: return
    for (f in files) {
        if (!f.isFile) continue
        if (olderThanMillis != null && now - f.lastModified() < olderThanMillis) continue
        f.delete()
    }
}

class ApkInstallFlow(
    val offer: ApkOffer,
    private val source: ApkSource,
    private val installer: ApkInstaller,
    private val dir: File,
    private val relay: ApkRelay? = null,
    private val now: () -> Long = System::currentTimeMillis,
) {
    private val mutable = MutableStateFlow(ApkInstallState(ApkPhase.Idle))
    val state: StateFlow<ApkInstallState> = mutable.asStateFlow()
    private val routeFlow = MutableStateFlow<ApkRoute?>(null)
    val route: StateFlow<ApkRoute?> = routeFlow.asStateFlow()

    @Volatile
    private var cancelled = false
    @Volatile
    private var busy = false
    private var file: File? = null

    suspend fun start() {
        if (busy) return
        busy = true
        cancelled = false
        try {
            run()
        } catch (e: ApkFailure) {
            discard()
            if (!cancelled) mutable.value = ApkInstallState(ApkPhase.Failed, error = e.error)
        } catch (e: CancellationException) {
            discard()
            throw e
        } catch (e: IOException) {
            discard()
            val space = e.message.orEmpty().contains("ENOSPC") || e.message.orEmpty().lowercase().contains("no space")
            if (!cancelled) mutable.value = ApkInstallState(ApkPhase.Failed, error = if (space) ApkError.Space else ApkError.Interrupted)
        } catch (e: Exception) {
            discard()
            if (!cancelled) mutable.value = ApkInstallState(ApkPhase.Failed, error = ApkError.Interrupted)
        } finally {
            if (cancelled) discard()
            source.close()
            relay?.close()
            busy = false
        }
    }

    fun cancel() {
        if (!busy || mutable.value.phase == ApkPhase.Installing) return
        cancelled = true
        source.close()
        relay?.close()
        mutable.value = ApkInstallState(ApkPhase.Idle)
    }

    private fun discard() {
        file?.let { if (it.exists()) it.delete() }
        file = null
    }

    private suspend fun run() {
        if (offer.expiredAt(now(), APK_EXPIRY_GRACE_MILLIS)) throw ApkFailure(ApkError.Expired)
        if (!installer.canInstall()) {
            mutable.value = ApkInstallState(ApkPhase.NeedPermission)
            return
        }
        cleanApkDir(dir)
        dir.mkdirs()
        val free = installer.freeBytes(dir)
        if (free != null && free < offer.size + APK_SPACE_MARGIN) throw ApkFailure(ApkError.Space)
        mutable.value = ApkInstallState(ApkPhase.Downloading, total = offer.size)
        val response = connect()
        if (response.length != null && response.length != offer.size) throw ApkFailure(ApkError.Size)
        val target = File(dir, "$APK_FILE_PREFIX${now()}.apk")
        file = target
        val digest = save(response, target)
        if (cancelled) return
        mutable.value = ApkInstallState(ApkPhase.Verifying, offer.size, offer.size)
        if (digest != offer.sha256) throw ApkFailure(ApkError.Sha)
        mutable.value = ApkInstallState(ApkPhase.Installing, offer.size, offer.size)
        when (installer.install(target)) {
            InstallStart.Started -> {
                file = null
                mutable.value = ApkInstallState(ApkPhase.Started)
            }
            InstallStart.NotAllowed -> {
                file = null
                mutable.value = ApkInstallState(ApkPhase.NeedPermission)
            }
            InstallStart.Failed -> throw ApkFailure(ApkError.InstallFailed)
        }
    }

    private suspend fun connect(): ApkResponse {
        var reached = false
        val canRelay = offer.ticket != null && relay != null
        for (url in offer.urls) {
            if (cancelled) throw ApkFailure(ApkError.Interrupted)
            try {
                val response = source.open(url)
                if (response.status == 200) {
                    routeFlow.value = ApkRoute.Wifi
                    return response
                }
                reached = true
                if (response.status in expiredStatuses) throw ApkFailure(ApkError.Expired)
            } catch (e: ApkFailure) {
                throw e
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                continue
            }
        }
        if (reached) throw ApkFailure(ApkError.Interrupted)
        if (!canRelay) throw ApkFailure(ApkError.Lan)
        if (cancelled) throw ApkFailure(ApkError.Interrupted)
        routeFlow.value = ApkRoute.Relay
        return relay!!.open(offer.ticket!!, offer.size)
    }

    private suspend fun save(response: ApkResponse, target: File): String {
        val hash = MessageDigest.getInstance("SHA-256")
        var got = 0L
        var last = 0L
        target.outputStream().buffered().use { out ->
            response.body { chunk ->
                if (cancelled) return@body false
                got += chunk.size
                if (got > offer.size) throw ApkFailure(ApkError.Size)
                hash.update(chunk)
                out.write(chunk)
                val at = now()
                if (at - last >= 120) {
                    last = at
                    mutable.value = ApkInstallState(ApkPhase.Downloading, got, offer.size)
                }
                true
            }
        }
        if (cancelled) return ""
        if (got < offer.size) throw ApkFailure(ApkError.Interrupted)
        return hash.digest().joinToString("") { "%02x".format(it) }
    }
}
