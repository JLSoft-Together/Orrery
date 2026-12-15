package dev.ccm.orrery.remote.feature.terminal.domain

object ReplayChunks {
    fun lfToCrLf(input: ByteArray): ByteArray {
        var extra = 0
        for (i in input.indices) if (input[i] == LF && (i == 0 || input[i - 1] != CR)) extra++
        if (extra == 0) return input
        val out = ByteArray(input.size + extra)
        var o = 0
        for (i in input.indices) {
            val b = input[i]
            if (b == LF && (i == 0 || input[i - 1] != CR)) out[o++] = CR
            out[o++] = b
        }
        return out
    }

    fun chunkCount(size: Int, chunk: Int): Int = if (size == 0) 0 else (size + chunk - 1) / chunk

    fun countLines(input: ByteArray): Int {
        var n = 0
        for (b in input) if (b == LF) n++
        return n
    }

    private const val LF: Byte = 10
    private const val CR: Byte = 13
}
