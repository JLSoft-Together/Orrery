package dev.ccm.orrery.remote.remote.session.data

import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import dev.ccm.orrery.remote.remote.machines.MAX_DEVICE_NAME
import dev.ccm.orrery.remote.remote.machines.friendlyDeviceName
import dev.ccm.orrery.remote.remote.session.HelloInfo
import dev.ccm.orrery.remote.remote.session.MAX_HELLO_VERSION
import dev.ccm.orrery.remote.remote.session.androidOsLabel
import dev.ccm.orrery.remote.remote.session.cleanHelloText
import dev.ccm.orrery.remote.remote.session.installIdOk
import dev.ccm.orrery.remote.remote.session.newInstallId

fun readAndroidHelloInfo(context: Context): HelloInfo {
    var version: String? = null
    var build: String? = null
    try {
        val info = if (Build.VERSION.SDK_INT >= 33) {
            context.packageManager.getPackageInfo(context.packageName, PackageManager.PackageInfoFlags.of(0))
        } else {
            @Suppress("DEPRECATION")
            context.packageManager.getPackageInfo(context.packageName, 0)
        }
        version = cleanHelloText(info.versionName, MAX_HELLO_VERSION)
        val code = if (Build.VERSION.SDK_INT >= 28) info.longVersionCode else {
            @Suppress("DEPRECATION")
            info.versionCode.toLong()
        }
        build = cleanHelloText(code.toString(), MAX_HELLO_VERSION)
    } catch (error: PackageManager.NameNotFoundException) {
        version = null
    }
    val name = friendlyDeviceName(fallback = "", manufacturer = Build.MANUFACTURER, model = Build.MODEL)
    return HelloInfo(
        appVersion = version,
        appBuild = build,
        model = cleanHelloText(name, MAX_DEVICE_NAME),
        os = androidOsLabel(Build.VERSION.RELEASE),
        installId = installIdOf(context),
    )
}

private const val INSTALL_PREFS = "orrery_install"
private const val INSTALL_KEY = "id"

@Synchronized
private fun installIdOf(context: Context): String {
    val prefs = context.getSharedPreferences(INSTALL_PREFS, Context.MODE_PRIVATE)
    prefs.getString(INSTALL_KEY, null)?.takeIf(::installIdOk)?.let { return it }
    val id = newInstallId()
    prefs.edit().putString(INSTALL_KEY, id).apply()
    return id
}
