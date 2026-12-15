package dev.ccm.orrery.remote.core.nav

import androidx.navigation3.runtime.NavBackStack
import androidx.navigation3.runtime.NavKey

class Navigator(private val backStack: NavBackStack<NavKey>) {
    fun go(key: NavKey) {
        backStack.add(key)
    }

    fun replace(key: NavKey) {
        backStack.add(key)
        if (backStack.size > 1) backStack.removeAt(backStack.lastIndex - 1)
    }

    fun back() {
        if (backStack.size > 1) backStack.removeAt(backStack.lastIndex)
    }
}
