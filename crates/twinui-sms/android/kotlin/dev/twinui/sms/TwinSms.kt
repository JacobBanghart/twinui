package dev.twinui.sms

import android.Manifest
import android.app.Activity
import android.app.Application
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.telephony.SmsManager
import android.telephony.SmsMessage
import android.util.Log
import androidx.activity.result.contract.ActivityResultContracts
import dev.twinui.runtime.TwinResult
import uniffi.twinui_sms.SmsError
import uniffi.twinui_sms.SmsPermission
import uniffi.twinui_sms.SmsPlatform
import uniffi.twinui_sms.installSmsPlatform
import uniffi.twinui_sms.smsPartDelivered
import uniffi.twinui_sms.smsPartSent
import uniffi.twinui_sms.smsPermissionAnswered

/**
 * twinui-sms on Android: SmsManager's multipart send, with an explicit PendingIntent per part for
 * "sent" and one for "delivered", both to [SmsStatusReceiver]. Android writes a message sent by an
 * app that isn't the default SMS app into the provider itself.
 */
object TwinSms {
    internal const val TAG = "twinui-sms"
    internal const val EXTRA_ID = "dev.twinui.sms.ID"
    internal const val EXTRA_KIND = "dev.twinui.sms.KIND"
    private lateinit var application: Application
    private lateinit var permission: TwinResult<String, Boolean>

    fun install(application: Application) {
        this.application = application
        permission = TwinResult(application, "twinui-sms-permission", ActivityResultContracts.RequestPermission()) { _, _ ->
            smsPermissionAnswered(Adapter.permission())
        }
        installSmsPlatform(Adapter)
    }

    private val asked get() = application.getSharedPreferences("twinui-sms", Context.MODE_PRIVATE)

    /** Each PendingIntent needs its own request code, or Android merges them. */
    private var nextCode = 0

    private object Adapter : SmsPlatform {
        private val main = Handler(Looper.getMainLooper())

        override fun permission(): SmsPermission = when {
            application.checkSelfPermission(Manifest.permission.SEND_SMS) == PackageManager.PERMISSION_GRANTED -> SmsPermission.GRANTED
            asked.getBoolean("asked", false) -> SmsPermission.DENIED
            else -> SmsPermission.UNDETERMINED
        }

        override fun requestPermission() {
            main.post {
                asked.edit().putBoolean("asked", true).apply()
                if (!permission.launch(Manifest.permission.SEND_SMS)) smsPermissionAnswered(permission())
            }
        }

        override fun sendText(id: ULong, to: String, body: String): UInt {
            if (!application.packageManager.hasSystemFeature(PackageManager.FEATURE_TELEPHONY_MESSAGING)) {
                smsPartSent(id, SmsError.Unavailable)
                return 0u
            }
            return try {
                @Suppress("DEPRECATION")
                val manager = if (Build.VERSION.SDK_INT >= 31) application.getSystemService(SmsManager::class.java) else SmsManager.getDefault()
                val parts = manager.divideMessage(body)
                val sent = ArrayList<PendingIntent>()
                val delivered = ArrayList<PendingIntent>()
                synchronized(this) {
                    for (i in parts.indices) {
                        sent += status(id, "sent", nextCode++)
                        delivered += status(id, "delivered", nextCode++)
                    }
                }
                manager.sendMultipartTextMessage(to, null, parts, sent, delivered)
                Log.i(TAG, "sending $id in ${parts.size} parts")
                parts.size.toUInt()
            } catch (e: SecurityException) {
                smsPartSent(id, SmsError.Denied)
                0u
            } catch (e: IllegalArgumentException) {
                smsPartSent(id, SmsError.Invalid)
                0u
            } catch (e: Exception) {
                smsPartSent(id, SmsError.Failed(e.toString()))
                0u
            }
        }

        private fun status(id: ULong, kind: String, code: Int): PendingIntent {
            val intent = Intent(application, SmsStatusReceiver::class.java).setPackage(application.packageName)
                .putExtra(EXTRA_ID, id.toLong()).putExtra(EXTRA_KIND, kind)
            // Mutable: the system adds the delivery report's PDU.
            val flags = PendingIntent.FLAG_ONE_SHOT or (if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0)
            return PendingIntent.getBroadcast(application, code, intent, flags)
        }
    }
}

/** One part's "sent" (the result code) or "delivered" (the report's status) report. */
class SmsStatusReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val id = intent.getLongExtra(TwinSms.EXTRA_ID, -1).takeIf { it >= 0 }?.toULong() ?: return
        val code = resultCode
        when (intent.getStringExtra(TwinSms.EXTRA_KIND)) {
            "sent" -> {
                Log.i(TwinSms.TAG, "$id sent: $code")
                smsPartSent(id, sentError(code))
            }
            "delivered" -> {
                val status = deliveryStatus(intent)
                Log.i(TwinSms.TAG, "$id delivered: $code, status $status")
                // GSM TP-Status: 0x00–0x1F delivered, 0x20–0x3F still trying, 0x40+ failed.
                when {
                    status == null || status < 0x20 -> smsPartDelivered(id, null)
                    status >= 0x40 -> smsPartDelivered(id, SmsError.NotDelivered)
                }
            }
        }
    }

    private fun sentError(code: Int): SmsError? = when (code) {
        Activity.RESULT_OK -> null
        SmsManager.RESULT_ERROR_NO_SERVICE -> SmsError.NoService
        SmsManager.RESULT_ERROR_RADIO_OFF -> SmsError.RadioOff
        SmsManager.RESULT_ERROR_NULL_PDU -> SmsError.Invalid
        else -> SmsError.Failed("SmsManager result $code")
    }

    private fun deliveryStatus(intent: Intent): Int? {
        val pdu = intent.getByteArrayExtra("pdu") ?: return null
        return runCatching { SmsMessage.createFromPdu(pdu, intent.getStringExtra("format")).status }.getOrNull()
    }
}
