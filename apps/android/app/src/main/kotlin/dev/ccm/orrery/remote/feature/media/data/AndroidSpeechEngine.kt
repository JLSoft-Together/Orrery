package dev.ccm.orrery.remote.feature.media.data

import android.Manifest
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.speech.RecognitionListener
import android.speech.RecognitionSupport
import android.speech.RecognitionSupportCallback
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import androidx.annotation.RequiresApi
import androidx.core.content.ContextCompat
import dev.ccm.orrery.remote.feature.media.domain.ON_DEVICE_SDK
import dev.ccm.orrery.remote.feature.media.domain.SPEECH_LOCALE_PROBE_MS
import dev.ccm.orrery.remote.feature.media.domain.SPEECH_MAX_MS
import dev.ccm.orrery.remote.feature.media.domain.SPEECH_PAUSE_MS
import dev.ccm.orrery.remote.feature.media.domain.SpeechEngine
import dev.ccm.orrery.remote.feature.media.domain.speechLanguage
import kotlin.coroutines.resume
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull

class AndroidSpeechEngine(
    private val context: Context,
    private val main: CoroutineDispatcher = Dispatchers.Main.immediate,
) : SpeechEngine {
    private val handler = Handler(Looper.getMainLooper())
    private var recognizer: SpeechRecognizer? = null
    private var onError: (String) -> Unit = {}
    private var onStatus: (String) -> Unit = {}
    private var autoStop: Runnable? = null

    override suspend fun init(onError: (String) -> Unit, onStatus: (String) -> Unit): Boolean = withContext(main) {
        this@AndroidSpeechEngine.onError = onError
        this@AndroidSpeechEngine.onStatus = onStatus
        granted() && SpeechRecognizer.isRecognitionAvailable(context)
    }

    override suspend fun hasPermission(): Boolean = granted()

    override suspend fun offlineFor(localeId: String): Boolean = withContext(main) {
        if (Build.VERSION.SDK_INT < ON_DEVICE_SDK) return@withContext false
        probeOnDevice(localeId)
    }

    override suspend fun listen(localeId: String, onDevice: Boolean, onResult: (String, Boolean) -> Unit) {
        withContext(main) {
            release()
            val created = if (onDevice && Build.VERSION.SDK_INT >= ON_DEVICE_SDK) onDeviceRecognizer() else SpeechRecognizer.createSpeechRecognizer(context)
            recognizer = created
            created.setRecognitionListener(listener(created, onResult))
            created.startListening(intent(localeId, onDevice))
            val stopper = Runnable { created.stopListening() }
            autoStop = stopper
            handler.postDelayed(stopper, SPEECH_MAX_MS)
        }
    }

    override suspend fun stop() {
        withContext(main) { recognizer?.stopListening() }
    }

    override suspend fun cancel() {
        withContext(main) { release() }
    }

    private fun granted(): Boolean =
        ContextCompat.checkSelfPermission(context, Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED

    private fun intent(localeId: String, preferOffline: Boolean): Intent =
        Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH)
            .putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
            .putExtra(RecognizerIntent.EXTRA_LANGUAGE, localeId.replace('_', '-'))
            .putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
            .putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, preferOffline)
            .putExtra(RecognizerIntent.EXTRA_SPEECH_INPUT_COMPLETE_SILENCE_LENGTH_MILLIS, SPEECH_PAUSE_MS)
            .putExtra(RecognizerIntent.EXTRA_SPEECH_INPUT_POSSIBLY_COMPLETE_SILENCE_LENGTH_MILLIS, SPEECH_PAUSE_MS)

    private fun listener(owner: SpeechRecognizer, onResult: (String, Boolean) -> Unit) = object : RecognitionListener {
        override fun onReadyForSpeech(params: Bundle?) = Unit

        override fun onBeginningOfSpeech() = Unit

        override fun onRmsChanged(rmsdB: Float) = Unit

        override fun onBufferReceived(buffer: ByteArray?) = Unit

        override fun onEndOfSpeech() = Unit

        override fun onEvent(eventType: Int, params: Bundle?) = Unit

        override fun onPartialResults(partialResults: Bundle?) {
            best(partialResults)?.let { onResult(it, false) }
        }

        override fun onResults(results: Bundle?) {
            best(results)?.let { onResult(it, true) }
            if (recognizer === owner) release()
            onStatus("done")
        }

        override fun onError(error: Int) {
            if (recognizer === owner) release()
            onError(error.toString())
        }
    }

    private fun best(bundle: Bundle?): String? =
        bundle?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)?.firstOrNull()

    private fun release() {
        autoStop?.let(handler::removeCallbacks)
        autoStop = null
        val current = recognizer ?: return
        recognizer = null
        try {
            current.cancel()
            current.destroy()
        } catch (error: RuntimeException) {
            return
        }
    }

    @RequiresApi(ON_DEVICE_SDK)
    private fun onDeviceRecognizer(): SpeechRecognizer = SpeechRecognizer.createOnDeviceSpeechRecognizer(context)

    @RequiresApi(ON_DEVICE_SDK)
    private suspend fun probeOnDevice(localeId: String): Boolean {
        if (!SpeechRecognizer.isOnDeviceRecognitionAvailable(context)) return false
        val language = speechLanguage(localeId)
        return withTimeoutOrNull(SPEECH_LOCALE_PROBE_MS) {
            suspendCancellableCoroutine { cont ->
                val probe = SpeechRecognizer.createOnDeviceSpeechRecognizer(context)
                cont.invokeOnCancellation { probe.destroy() }
                probe.checkRecognitionSupport(
                    intent(localeId, true),
                    ContextCompat.getMainExecutor(context),
                    object : RecognitionSupportCallback {
                        override fun onSupportResult(recognitionSupport: RecognitionSupport) {
                            val installed = recognitionSupport.installedOnDeviceLanguages.any { speechLanguage(it) == language }
                            probe.destroy()
                            if (cont.isActive) cont.resume(installed)
                        }

                        override fun onError(error: Int) {
                            probe.destroy()
                            if (cont.isActive) cont.resume(false)
                        }
                    },
                )
            }
        } ?: false
    }
}
