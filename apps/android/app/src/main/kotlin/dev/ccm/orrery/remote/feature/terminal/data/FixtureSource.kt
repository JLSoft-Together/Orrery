package dev.ccm.orrery.remote.feature.terminal.data

import android.content.Context
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.feature.terminal.domain.ReplayChunks

class FixtureSource(private val context: Context) {
    fun load(): ByteArray {
        val raw = context.resources.openRawResource(R.raw.terminal_fixture).use { it.readBytes() }
        return ReplayChunks.lfToCrLf(raw)
    }
}
