package dev.ccm.orrery.remote.feature.apkinstall.data

import android.app.PendingIntent
import android.content.ActivityNotFoundException
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.net.Uri
import android.os.Build
import android.os.StatFs
import android.provider.Settings
import dev.ccm.orrery.remote.feature.apkinstall.engine.ApkInstaller
import dev.ccm.orrery.remote.feature.apkinstall.engine.InstallStart
import java.io.File
import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

const val APK_DIR = "apk_offer"
const val ACTION_INSTALL_STATUS = "dev.ccm.orrery.remote.APK_INSTALL_STATUS"

class AndroidApkInstaller(private val context: Context) : ApkInstaller {
    val dir: File get() = File(context.cacheDir, APK_DIR)

    override fun canInstall(): Boolean = context.packageManager.canRequestPackageInstalls()

    override fun openSettings() {
        try {
            context.startActivity(
                Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + context.packageName))
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
            )
        } catch (e: ActivityNotFoundException) {
            return
        }
    }

    override fun freeBytes(dir: File): Long? = try {
        dir.mkdirs()
        StatFs(dir.absolutePath).availableBytes
    } catch (e: IllegalArgumentException) {
        null
    }

    private fun inside(file: File): Boolean = try {
        val f = file.canonicalFile
        f.parentFile == dir.canonicalFile && f.isFile && f.name.endsWith(".apk")
    } catch (e: IOException) {
        false
    }

    override suspend fun install(file: File): InstallStart = withContext(Dispatchers.IO) {
        if (!canInstall()) return@withContext InstallStart.NotAllowed
        if (!inside(file)) return@withContext InstallStart.Failed
        val installer = context.packageManager.packageInstaller
        val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
        params.setSize(file.length())
        if (Build.VERSION.SDK_INT >= 31) params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_REQUIRED)
        var id = -1
        try {
            id = installer.createSession(params)
            installer.openSession(id).use { session ->
                file.inputStream().use { input ->
                    session.openWrite("base.apk", 0, file.length()).use { out ->
                        input.copyTo(out)
                        session.fsync(out)
                    }
                }
                val intent = Intent(context, ApkInstallReceiver::class.java).setAction(ACTION_INSTALL_STATUS).setPackage(context.packageName)
                val flags = PendingIntent.FLAG_UPDATE_CURRENT or (if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0)
                session.commit(PendingIntent.getBroadcast(context, id, intent, flags).intentSender)
            }
            file.delete()
            InstallStart.Started
        } catch (e: Exception) {
            if (id >= 0) runCatching { installer.abandonSession(id) }
            InstallStart.Failed
        }
    }
}

class ApkInstallReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != ACTION_INSTALL_STATUS) return
        val status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)
        if (status != PackageInstaller.STATUS_PENDING_USER_ACTION) return
        val confirm = if (Build.VERSION.SDK_INT >= 33) {
            intent.getParcelableExtra(Intent.EXTRA_INTENT, Intent::class.java)
        } else {
            @Suppress("DEPRECATION")
            intent.getParcelableExtra(Intent.EXTRA_INTENT)
        } ?: return
        try {
            context.startActivity(confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        } catch (e: ActivityNotFoundException) {
            return
        }
    }
}
