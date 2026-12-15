package dev.ccm.orrery.remote.core.di

import android.content.Context
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.core.time.SystemClock
import dev.ccm.orrery.remote.feature.migration.di.MigrationModule
import dev.ccm.orrery.remote.remote.ffi.RemoteFfi
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers

class AppGraph(context: Context) {
    val appContext: Context = context.applicationContext
    val io: CoroutineDispatcher = Dispatchers.IO
    val clock: AppClock = SystemClock
    val ffi: RemoteFfi by lazy { RemoteFfi() }
    val migration: MigrationModule by lazy { MigrationModule(appContext, ffi, io) }
}
