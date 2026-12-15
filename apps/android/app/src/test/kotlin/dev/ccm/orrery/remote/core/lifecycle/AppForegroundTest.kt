package dev.ccm.orrery.remote.core.lifecycle

import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class AppForegroundTest {
    private class Owner : LifecycleOwner {
        val registry: LifecycleRegistry = LifecycleRegistry.createUnsafe(this)
        override val lifecycle: Lifecycle
            get() = registry
    }

    @Test
    fun followsStartAndStop() {
        val owner = Owner()
        owner.registry.handleLifecycleEvent(Lifecycle.Event.ON_CREATE)
        val fg = AppForeground(owner.lifecycle)
        assertFalse(fg.isForeground)
        owner.registry.handleLifecycleEvent(Lifecycle.Event.ON_START)
        assertTrue(fg.flow.value)
        owner.registry.handleLifecycleEvent(Lifecycle.Event.ON_RESUME)
        assertTrue(fg.isForeground)
        owner.registry.handleLifecycleEvent(Lifecycle.Event.ON_STOP)
        assertFalse(fg.isForeground)
    }
}
