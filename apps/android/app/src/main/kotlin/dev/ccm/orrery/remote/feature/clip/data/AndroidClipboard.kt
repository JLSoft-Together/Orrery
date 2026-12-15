package dev.ccm.orrery.remote.feature.clip.data

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import dev.ccm.orrery.remote.feature.clip.domain.Clipboard
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class AndroidClipboard(
    private val context: Context,
    private val main: CoroutineDispatcher = Dispatchers.Main.immediate,
) : Clipboard {
    private val manager: ClipboardManager
        get() = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager

    override suspend fun read(): String? = withContext(main) {
        val clip = manager.primaryClip ?: return@withContext null
        if (clip.itemCount == 0) return@withContext null
        clip.getItemAt(0).coerceToText(context)?.toString()
    }

    override suspend fun write(text: String) {
        withContext(main) { manager.setPrimaryClip(ClipData.newPlainText("orrery", text)) }
    }
}
