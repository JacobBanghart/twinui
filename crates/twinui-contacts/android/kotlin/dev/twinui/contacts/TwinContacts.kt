package dev.twinui.contacts

import android.Manifest
import android.app.Application
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.provider.ContactsContract
import androidx.activity.result.contract.ActivityResultContracts
import dev.twinui.runtime.TwinResult
import uniffi.twinui_contacts.ContactsPlatform
import uniffi.twinui_contacts.Pick
import uniffi.twinui_contacts.contactsPicked
import uniffi.twinui_contacts.installContactsPlatform

/**
 * twinui-contacts on Android: the contacts permission, then the system's contact list. Both are
 * [TwinResult]s, so an answer that comes back after the activity was recreated still arrives.
 */
object TwinContacts {
    private lateinit var picker: TwinResult<Intent, androidx.activity.result.ActivityResult>
    private lateinit var permission: TwinResult<Array<String>, Map<String, Boolean>>

    fun install(application: Application) {
        picker = TwinResult(application, "twinui-contacts-pick", ActivityResultContracts.StartActivityForResult()) { activity, result ->
            val id = result.data?.data?.lastPathSegment ?: return@TwinResult contactsPicked(Pick.Cancelled)
            contactsPicked(runCatching { Adapter.read(activity, id) }.getOrElse { Pick.Failed })
        }
        permission = TwinResult(application, "twinui-contacts-permission", ActivityResultContracts.RequestMultiplePermissions()) { activity, grants ->
            when {
                grants[Manifest.permission.READ_CONTACTS] != true -> contactsPicked(Pick.Denied)
                !picker.launch(Intent(Intent.ACTION_PICK).setType(ContactsContract.Contacts.CONTENT_TYPE), activity) -> contactsPicked(Pick.Failed)
            }
        }
        installContactsPlatform(Adapter)
    }

    private object Adapter : ContactsPlatform {
        private val main = Handler(Looper.getMainLooper())

        override fun pick() {
            main.post {
                if (!permission.launch(arrayOf(Manifest.permission.READ_CONTACTS, Manifest.permission.WRITE_CONTACTS))) {
                    contactsPicked(Pick.Failed)
                }
            }
        }

        /** The person's display name and first non-empty phone number. */
        fun read(context: Context, id: String): Pick {
            val resolver = context.contentResolver
            val name = resolver.query(
                Uri.withAppendedPath(ContactsContract.Contacts.CONTENT_URI, id),
                arrayOf(ContactsContract.Contacts.DISPLAY_NAME), null, null, null,
            )?.use { if (it.moveToFirst()) it.getString(0).orEmpty().trim() else "" }.orEmpty()
            val phone = resolver.query(
                ContactsContract.CommonDataKinds.Phone.CONTENT_URI,
                arrayOf(ContactsContract.CommonDataKinds.Phone.NUMBER),
                "${ContactsContract.CommonDataKinds.Phone.CONTACT_ID} = ?", arrayOf(id), null,
            )?.use { c ->
                generateSequence { if (c.moveToNext()) c.getString(0)?.trim().orEmpty() else null }.firstOrNull { it.isNotEmpty() }
            }.orEmpty()
            return Pick.Picked(name, phone)
        }
    }
}
