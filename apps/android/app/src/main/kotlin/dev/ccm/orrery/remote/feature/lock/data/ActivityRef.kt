package dev.ccm.orrery.remote.feature.lock.data

import androidx.fragment.app.FragmentActivity
import androidx.lifecycle.DefaultLifecycleObserver
import androidx.lifecycle.LifecycleOwner
import java.lang.ref.WeakReference
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map

class ActivityRef {
    private val current = MutableStateFlow<WeakReference<FragmentActivity>?>(null)

    fun attach(activity: FragmentActivity) {
        current.value = WeakReference(activity)
        activity.lifecycle.addObserver(object : DefaultLifecycleObserver {
            override fun onDestroy(owner: LifecycleOwner) {
                if (current.value?.get() === activity) current.value = null
            }
        })
    }

    suspend fun await(): FragmentActivity = current.map { it?.get() }.filterNotNull().first()
}
