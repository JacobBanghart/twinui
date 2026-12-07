package dev.twinui.links

import android.app.Application
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.util.Log
import dev.twinui.runtime.TwinRuntime
import uniffi.twinui_links.LinksPlatform
import uniffi.twinui_links.TextResult
import uniffi.twinui_links.installLinksPlatform
import uniffi.twinui_links.linksOpenFinished
import uniffi.twinui_links.linksTextFinished

/** twinui-links on Android: each URL becomes the intent Android expects for it. */
object TwinLinks {
    fun install(application: Application) {
        installLinksPlatform(Adapter)
    }

    private object Adapter : LinksPlatform {
        private val main = Handler(Looper.getMainLooper())

        /** The messages app, with everyone on one smsto: (it makes the group); it doesn't report back. */
        override fun composeText(recipients: List<String>, body: String) {
            main.post {
                val intent = Intent(Intent.ACTION_SENDTO, Uri.parse("smsto:" + recipients.joinToString(";")))
                    .putExtra("sms_body", body)
                linksTextFinished(if (start(intent, "a text")) TextResult.HANDED_OFF else TextResult.UNAVAILABLE)
            }
        }

        override fun openUrl(id: ULong, url: String) {
            val uri = Uri.parse(url)
            val intent = when (uri.scheme) {
                // The dialer with the number in: placing the call needs no permission.
                "tel" -> Intent(Intent.ACTION_DIAL, uri)
                // Android takes the body as an extra on smsto:, not in the URI.
                "sms" -> {
                    val (number, query) = uri.schemeSpecificPart.split("?", limit = 2).let { it[0] to it.getOrNull(1) }
                    Intent(Intent.ACTION_SENDTO, Uri.parse("smsto:$number")).apply {
                        query?.removePrefix("body=")?.let { putExtra("sms_body", it) }
                    }
                }
                "mailto" -> Intent(Intent.ACTION_SENDTO, uri)
                else -> Intent(Intent.ACTION_VIEW, uri)
            }
            linksOpenFinished(id, start(intent, url))
        }

        private fun start(intent: Intent, what: String): Boolean = try {
            val activity = TwinRuntime.activity
            if (activity != null) {
                activity.startActivity(intent)
            } else {
                TwinRuntime.application.startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            }
            true
        } catch (e: ActivityNotFoundException) {
            Log.w("twinui", "Nothing opens $what", e)
            false
        }
    }
}
