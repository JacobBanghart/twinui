package dev.twinui.runtime

import android.app.AlertDialog
import android.app.DatePickerDialog
import java.util.Calendar
import android.os.Handler
import android.os.Looper
import uniffi.twinui.DialogPresenter
import uniffi.twinui.DateRequest
import uniffi.twinui.Day
import uniffi.twinui.DialogRequest
import uniffi.twinui.dialogDateAnswered
import uniffi.twinui.dialogAnswered
import uniffi.twinui.clipboardPlatform
import uniffi.twinui.dialogPresenter

/** twinui::dialog on Android: the platform's AlertDialog, over the activity in front. */
object TwinDialogs : DialogPresenter {
    private val main = Handler(Looper.getMainLooper())

    fun install() {
        dialogPresenter(this)
        clipboardPlatform(Clipboard)
    }

    /** twinui::clipboard: the system clipboard. */
    private object Clipboard : uniffi.twinui.ClipboardPlatform {
        override fun copy(text: String): Boolean = runCatching {
            val manager = TwinRuntime.application.getSystemService(android.content.ClipboardManager::class.java)
            manager!!.setPrimaryClip(android.content.ClipData.newPlainText(null, text))
        }.isSuccess
    }

    override fun present(request: DialogRequest) {
        main.post {
            val activity = TwinRuntime.activity ?: return@post dialogAnswered(cancelIndex(request).toUInt())
            val builder = AlertDialog.Builder(activity).setTitle(request.title).setMessage(request.message)
            // Up to three: the cancel one on the left (negative), the others positive and neutral.
            val cancel = cancelIndex(request)
            request.buttons.forEachIndexed { index, button ->
                val answer = { dialogAnswered(index.toUInt()) }
                when {
                    index == cancel -> builder.setNegativeButton(button.label) { _, _ -> answer() }
                    index == request.buttons.lastIndex -> builder.setPositiveButton(button.label) { _, _ -> answer() }
                    else -> builder.setNeutralButton(button.label) { _, _ -> answer() }
                }
            }
            builder.setOnCancelListener { dialogAnswered(cancel.toUInt()) }
            builder.show()
        }
    }

    /** twinui::dialog::date: the platform's DatePickerDialog, with its own OK and Cancel. */
    override fun presentDate(request: DateRequest) {
        main.post {
            val activity = TwinRuntime.activity ?: return@post dialogDateAnswered(null)
            val initial = request.initial
            // DatePickerDialog counts months from 0.
            val dialog = DatePickerDialog(activity, { _, year, month, day ->
                dialogDateAnswered(Day(year, (month + 1).toUInt(), day.toUInt()))
            }, initial.year, initial.month.toInt() - 1, initial.day.toInt())
            request.latest?.let { latest ->
                dialog.datePicker.maxDate = Calendar.getInstance().apply {
                    set(latest.year, latest.month.toInt() - 1, latest.day.toInt(), 23, 59, 59)
                }.timeInMillis
            }
            dialog.setOnCancelListener { dialogDateAnswered(null) }
            dialog.show()
        }
    }

    /** The cancel button, or the first one: what backing out of the dialog answers. */
    private fun cancelIndex(request: DialogRequest) =
        request.buttons.indexOfFirst { it.role == "cancel" }.takeIf { it >= 0 } ?: 0
}
