package dev.twinui.installer

import android.app.Application
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.provider.Settings
import android.util.Log
import dev.twinui.runtime.TwinRuntime
import dev.twinui.runtime.TwinStart
import uniffi.twinui_installer.InstallFailure
import uniffi.twinui_installer.InstallStatus
import uniffi.twinui_installer.InstallerPlatform
import uniffi.twinui_installer.installInstallerPlatform
import uniffi.twinui_installer.installerFailure
import uniffi.twinui_installer.installerStatus
import java.io.File
import java.util.concurrent.Executors

/**
 * twinui-installer on Android: a PackageInstaller session per install, asking for no user action
 * (Android 12+), its status delivered to [InstallReceiver]. When Android wants the person to
 * confirm, the receiver starts the confirmation it was handed.
 */
object TwinInstaller {
    internal const val TAG = "twinui-installer"
    internal const val EXTRA_ID = "dev.twinui.installer.ID"
    private lateinit var application: Application

    fun install(application: Application) {
        this.application = application
        installInstallerPlatform(Adapter)
    }

    private object Adapter : InstallerPlatform {
        private val writer = Executors.newSingleThreadExecutor { Thread(it, "twinui-installer") }

        override fun install(id: ULong, path: String) {
            writer.execute {
                runCatching { commit(id, File(path)) }.onFailure {
                    Log.w(TAG, "install failed before committing", it)
                    val failure = when (it) {
                        is SecurityException -> InstallFailure.Denied
                        is java.io.FileNotFoundException -> InstallFailure.Invalid(it.toString())
                        else -> InstallFailure.Failed(it.toString())
                    }
                    installerStatus(id, InstallStatus.Failed(failure))
                }
            }
        }

        private fun commit(id: ULong, apk: File) {
            val installer = application.packageManager.packageInstaller
            val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
            if (Build.VERSION.SDK_INT >= 31) params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED)
            if (Build.VERSION.SDK_INT >= 26) params.setInstallReason(PackageManager.INSTALL_REASON_USER)
            params.setSize(apk.length())
            val session = installer.createSession(params)
            installer.openSession(session).use { s ->
                apk.inputStream().use { input ->
                    s.openWrite("base.apk", 0, apk.length()).use { output ->
                        input.copyTo(output, 1 shl 16)
                        s.fsync(output)
                    }
                }
                val intent = Intent(application, InstallReceiver::class.java).setPackage(application.packageName).putExtra(EXTRA_ID, id.toLong())
                val flags = PendingIntent.FLAG_UPDATE_CURRENT or (if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0)
                s.commit(PendingIntent.getBroadcast(application, session, intent, flags).intentSender)
            }
            Log.i(TAG, "session $session committed for ${apk.name}")
        }

        // Below Android 8, one switch for every app: "Unknown sources", in Security.
        @Suppress("DEPRECATION")
        override fun canInstall(): Boolean =
            if (Build.VERSION.SDK_INT >= 26) application.packageManager.canRequestPackageInstalls()
            else Settings.Secure.getInt(application.contentResolver, Settings.Secure.INSTALL_NON_MARKET_APPS, 0) == 1

        override fun openInstallSettings(): Boolean = runCatching {
            val intent =
                if (Build.VERSION.SDK_INT >= 26) Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:${application.packageName}"))
                else Intent(Settings.ACTION_SECURITY_SETTINGS)
            val from: Context = TwinRuntime.activity ?: application.also { intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK) }
            from.startActivity(intent)
        }.isSuccess
    }
}

/** A session's status: pending (start Android's confirmation), installed, or failed. */
class InstallReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val id = intent.getLongExtra(TwinInstaller.EXTRA_ID, -1)
        if (id < 0) return
        val status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)
        val message = intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE).orEmpty()
        Log.i(TwinInstaller.TAG, "status $status $message")
        val done = goAsync()
        TwinStart.afterStart {
            try {
                when (status) {
                    PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                        @Suppress("DEPRECATION")
                        val confirm = if (Build.VERSION.SDK_INT >= 33) intent.getParcelableExtra(Intent.EXTRA_INTENT, Intent::class.java) else intent.getParcelableExtra(Intent.EXTRA_INTENT)
                        if (confirm != null) {
                            val from: Context = TwinRuntime.activity ?: context.also { confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK) }
                            runCatching { from.startActivity(confirm) }.onFailure { Log.w(TwinInstaller.TAG, "couldn't show the confirmation", it) }
                        }
                        installerStatus(id.toULong(), InstallStatus.PendingUserAction)
                    }
                    PackageInstaller.STATUS_SUCCESS -> installerStatus(id.toULong(), InstallStatus.Installed)
                    else -> installerStatus(id.toULong(), InstallStatus.Failed(installerFailure(status, message)))
                }
            } finally {
                done.finish()
            }
        }
    }
}
