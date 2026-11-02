package dev.twinui.contacts

import android.Manifest
import android.app.Application
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.provider.ContactsContract
import androidx.activity.ComponentActivity
import androidx.activity.result.contract.ActivityResultContracts
import dev.twinui.runtime.TwinRuntime
import uniffi.twinui_contacts.ContactsPlatform
import uniffi.twinui_contacts.Pick
import uniffi.twinui_contacts.contactsPicked
import uniffi.twinui_contacts.installContactsPlatform

/** twinui-contacts on Android: the contacts permission, then the system's contact list. */
object TwinContacts {
    fun install(application: Application) {
        installContactsPlatform(Adapter)
    }

    private object Adapter : ContactsPlatform {
        private val main = Handler(Looper.getMainLooper())

        override fun pick() {
            main.post {
                val activity = TwinRuntime.activity as? ComponentActivity ?: return@post contactsPicked(Pick.Failed)
                val registry = activity.activityResultRegistry
                // Registered for one use each and dropped after: this runs outside any composition.
                lateinit var picker: androidx.activity.result.ActivityResultLauncher<Intent>
                picker = registry.register("twinui-contacts-pick", ActivityResultContracts.StartActivityForResult()) { result ->
                    picker.unregister()
                    val id = result.data?.data?.lastPathSegment ?: return@register contactsPicked(Pick.Cancelled)
                    val pick = runCatching { read(activity, id) }.getOrElse { return@register contactsPicked(Pick.Failed) }
                    contactsPicked(pick)
                }
                lateinit var permission: androidx.activity.result.ActivityResultLauncher<Array<String>>
                permission = registry.register("twinui-contacts-permission", ActivityResultContracts.RequestMultiplePermissions()) { grants ->
                    permission.unregister()
                    if (grants[Manifest.permission.READ_CONTACTS] == true) {
                        picker.launch(Intent(Intent.ACTION_PICK).setType(ContactsContract.Contacts.CONTENT_TYPE))
                    } else {
                        picker.unregister()
                        contactsPicked(Pick.Denied)
                    }
                }
                permission.launch(arrayOf(Manifest.permission.READ_CONTACTS, Manifest.permission.WRITE_CONTACTS))
            }
        }

        /** The person's display name and first non-empty phone number. */
        private fun read(context: Context, id: String): Pick {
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
