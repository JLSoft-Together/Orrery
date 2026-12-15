package dev.ccm.orrery.remote.core.nav

import androidx.navigation3.runtime.NavBackStack
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.feature.deeplink.api.LinkNav

class Navigator(private val backStack: NavBackStack<NavKey>) : LinkNav {
    override fun go(key: NavKey) {
        backStack.add(key)
    }

    fun replace(key: NavKey) {
        backStack.add(key)
        if (backStack.size > 1) backStack.removeAt(backStack.lastIndex - 1)
    }

    override fun reset(keys: List<NavKey>) {
        if (keys.isEmpty()) return
        val old = backStack.size
        backStack.addAll(keys)
        repeat(old) { backStack.removeAt(0) }
    }

    fun back() {
        if (backStack.size > 1) backStack.removeAt(backStack.lastIndex)
    }
}
