package dev.ccm.orrery.remote.core.time

fun interface AppClock {
    fun nowMillis(): Long
}

object SystemClock : AppClock {
    override fun nowMillis(): Long = System.currentTimeMillis()
}
