package dev.ccm.orrery.remote.feature.lock.data

import android.app.KeyguardManager
import android.content.Context
import androidx.biometric.BiometricManager.Authenticators.BIOMETRIC_WEAK
import androidx.biometric.BiometricManager.Authenticators.DEVICE_CREDENTIAL
import androidx.biometric.BiometricPrompt
import androidx.core.content.ContextCompat
import androidx.fragment.app.FragmentActivity
import androidx.lifecycle.withResumed
import dev.ccm.orrery.remote.feature.lock.domain.DeviceAuth
import dev.ccm.orrery.remote.remote.command.AuthOutcome
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class BiometricDeviceAuth(
    private val context: Context,
    private val activities: ActivityRef,
    private val reason: () -> String,
) : DeviceAuth {
    @Volatile
    private var noCredentials = false

    private fun deviceSecure(): Boolean? = context.getSystemService(KeyguardManager::class.java)?.isDeviceSecure

    override suspend fun isDeviceInsecure(): Boolean {
        val secure = deviceSecure() ?: return noCredentials
        return !secure
    }

    override suspend fun authenticate(): AuthOutcome = withContext(Dispatchers.Main) {
        if (deviceSecure() == false) {
            noCredentials = true
            return@withContext AuthOutcome.NotAvailable
        }
        val activity = activities.await()
        val result = CompletableDeferred<AuthOutcome>()
        var prompt: BiometricPrompt? = null
        activity.withResumed {
            prompt = start(activity, result)
        }
        try {
            result.await()
        } finally {
            if (!result.isCompleted) prompt?.cancelAuthentication()
        }
    }

    private fun start(activity: FragmentActivity, result: CompletableDeferred<AuthOutcome>): BiometricPrompt? {
        val callback = object : BiometricPrompt.AuthenticationCallback() {
            override fun onAuthenticationSucceeded(res: BiometricPrompt.AuthenticationResult) {
                result.complete(AuthOutcome.Success)
            }

            override fun onAuthenticationError(code: Int, message: CharSequence) {
                result.complete(mapError(code))
            }
        }
        val info = BiometricPrompt.PromptInfo.Builder()
            .setTitle(reason())
            .setAllowedAuthenticators(BIOMETRIC_WEAK or DEVICE_CREDENTIAL)
            .build()
        return try {
            BiometricPrompt(activity, ContextCompat.getMainExecutor(activity), callback).also { it.authenticate(info) }
        } catch (error: Exception) {
            result.complete(AuthOutcome.Failed)
            null
        }
    }

    private fun mapError(code: Int): AuthOutcome = when (code) {
        BiometricPrompt.ERROR_NO_DEVICE_CREDENTIAL, BiometricPrompt.ERROR_NO_BIOMETRICS, BiometricPrompt.ERROR_HW_NOT_PRESENT -> noScreenLock()
        BiometricPrompt.ERROR_USER_CANCELED,
        BiometricPrompt.ERROR_NEGATIVE_BUTTON,
        BiometricPrompt.ERROR_CANCELED,
        BiometricPrompt.ERROR_TIMEOUT,
        -> AuthOutcome.Cancelled
        else -> AuthOutcome.Failed
    }

    private fun noScreenLock(): AuthOutcome {
        if (deviceSecure() == true) return AuthOutcome.Failed
        noCredentials = true
        return AuthOutcome.NotAvailable
    }
}
