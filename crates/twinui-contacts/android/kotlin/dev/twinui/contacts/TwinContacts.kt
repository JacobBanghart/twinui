package dev.twinui.contacts

import android.Manifest
import android.app.Application
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.provider.ContactsContract
import androidx.activity.result.contract.ActivityResultContracts
import dev.twinui.runtime.TwinResult
import uniffi.twinui_contacts.ContactMatch
import uniffi.twinui_contacts.ContactPhone
import uniffi.twinui_contacts.ContactsError
import uniffi.twinui_contacts.ContactsPermission
import uniffi.twinui_contacts.ContactsPlatform
import uniffi.twinui_contacts.Pick
import uniffi.twinui_contacts.contactsFound
import uniffi.twinui_contacts.contactsPermissionAnswered
import uniffi.twinui_contacts.contactsPicked
import uniffi.twinui_contacts.installContactsPlatform
import java.util.concurrent.Executors

/**
 * twinui-contacts on Android: the system's phone-number picker, which grants the app the one
 * entry picked and needs no permission (pick_phone); or the contacts permission, then the
 * system's contact list (pick). Each is a [TwinResult], so an answer that comes back after the
 * activity was recreated still arrives.
 */
object TwinContacts {
    private lateinit var picker: TwinResult<Intent, androidx.activity.result.ActivityResult>
    private lateinit var phonePicker: TwinResult<Intent, androidx.activity.result.ActivityResult>
    private lateinit var permission: TwinResult<Array<String>, Map<String, Boolean>>
    /** The permission alone (request_permission), without the picker after it. */
    private lateinit var permissionOnly: TwinResult<Array<String>, Map<String, Boolean>>
    private lateinit var application: Application

    /** Reading the provider: off the main thread. */
    private val lookups = Executors.newSingleThreadExecutor { Thread(it, "twinui-contacts") }

    fun install(application: Application) {
        this.application = application
        phonePicker = TwinResult(application, "twinui-contacts-pick-phone", ActivityResultContracts.StartActivityForResult()) { _, result ->
            val entry = result.data?.data ?: return@TwinResult contactsPicked(Pick.Cancelled)
            // The picker granted the app this one entry (FLAG_GRANT_READ_URI_PERMISSION).
            lookups.execute { contactsPicked(runCatching { Adapter.readPhone(application, entry) }.getOrElse { Pick.Failed }) }
        }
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
        permissionOnly = TwinResult(application, "twinui-contacts-permission-only", ActivityResultContracts.RequestMultiplePermissions()) { _, _ ->
            contactsPermissionAnswered(Adapter.permission())
        }
        installContactsPlatform(Adapter)
    }

    /** Whether READ_CONTACTS was asked for: Android doesn't tell "not asked" from "denied". */
    private val asked get() = application.getSharedPreferences("twinui-contacts", Context.MODE_PRIVATE)

    private object Adapter : ContactsPlatform {
        private val main = Handler(Looper.getMainLooper())

        override fun pickPhone() {
            main.post {
                val numbers = Intent(Intent.ACTION_PICK, ContactsContract.CommonDataKinds.Phone.CONTENT_URI)
                val shown = try {
                    phonePicker.launch(numbers)
                } catch (e: android.content.ActivityNotFoundException) {
                    false // No contacts app (a work profile without one, say).
                }
                if (!shown) contactsPicked(Pick.Failed)
            }
        }

        override fun pick() {
            main.post {
                asked.edit().putBoolean("asked", true).apply()
                if (!permission.launch(arrayOf(Manifest.permission.READ_CONTACTS, Manifest.permission.WRITE_CONTACTS))) {
                    contactsPicked(Pick.Failed)
                }
            }
        }

        override fun permission(): ContactsPermission = when {
            application.checkSelfPermission(Manifest.permission.READ_CONTACTS) == PackageManager.PERMISSION_GRANTED -> ContactsPermission.GRANTED
            asked.getBoolean("asked", false) -> ContactsPermission.DENIED
            else -> ContactsPermission.UNDETERMINED
        }

        override fun requestPermission() {
            main.post {
                asked.edit().putBoolean("asked", true).apply()
                if (!permissionOnly.launch(arrayOf(Manifest.permission.READ_CONTACTS, Manifest.permission.WRITE_CONTACTS))) {
                    contactsPermissionAnswered(permission())
                }
            }
        }

        override fun find(id: ULong, name: String) {
            lookups.execute {
                val found = runCatching { lookup(application, name) }
                found.onSuccess { contactsFound(id, it, null) }
                    .onFailure { contactsFound(id, emptyList(), if (it is SecurityException) ContactsError.Denied else ContactsError.Failed(it.toString())) }
            }
        }

        /** People whose name matches (the provider's filter: any word's start), with their numbers. */
        private fun lookup(context: Context, name: String): List<ContactMatch> {
            val resolver = context.contentResolver
            val people = LinkedHashMap<Long, String>()
            resolver.query(
                Uri.withAppendedPath(ContactsContract.Contacts.CONTENT_FILTER_URI, Uri.encode(name)),
                arrayOf(ContactsContract.Contacts._ID, ContactsContract.Contacts.DISPLAY_NAME_PRIMARY), null, null, null,
            )?.use { c -> while (c.moveToNext()) people[c.getLong(0)] = c.getString(1).orEmpty().trim() }
            if (people.isEmpty()) return emptyList()
            val phones = HashMap<Long, MutableList<Pair<Boolean, ContactPhone>>>()
            val ids = people.keys.joinToString(",")
            resolver.query(
                ContactsContract.CommonDataKinds.Phone.CONTENT_URI,
                arrayOf(
                    ContactsContract.CommonDataKinds.Phone.CONTACT_ID, ContactsContract.CommonDataKinds.Phone.NUMBER,
                    ContactsContract.CommonDataKinds.Phone.TYPE, ContactsContract.CommonDataKinds.Phone.LABEL,
                    ContactsContract.CommonDataKinds.Phone.IS_SUPER_PRIMARY,
                ),
                "${ContactsContract.CommonDataKinds.Phone.CONTACT_ID} IN ($ids)", null, null,
            )?.use { c ->
                while (c.moveToNext()) {
                    val number = c.getString(1)?.trim().orEmpty()
                    if (number.isEmpty()) continue
                    val label = when (c.getInt(2)) {
                        ContactsContract.CommonDataKinds.Phone.TYPE_MOBILE -> "mobile"
                        ContactsContract.CommonDataKinds.Phone.TYPE_HOME -> "home"
                        ContactsContract.CommonDataKinds.Phone.TYPE_WORK, ContactsContract.CommonDataKinds.Phone.TYPE_WORK_MOBILE -> "work"
                        ContactsContract.CommonDataKinds.Phone.TYPE_CUSTOM -> c.getString(3)?.trim().orEmpty().ifEmpty { "other" }
                        else -> "other"
                    }
                    phones.getOrPut(c.getLong(0)) { ArrayList() }.add((c.getInt(4) != 0) to ContactPhone(number, label))
                }
            }
            return people.map { (id, display) ->
                ContactMatch(display, phones[id].orEmpty().sortedByDescending { it.first }.map { it.second })
            }
        }

        /** The picked number's entry: its contact's display name and the number. */
        fun readPhone(context: Context, entry: Uri): Pick {
            val projection = arrayOf(ContactsContract.CommonDataKinds.Phone.DISPLAY_NAME, ContactsContract.CommonDataKinds.Phone.NUMBER)
            return context.contentResolver.query(entry, projection, null, null, null)?.use {
                if (it.moveToFirst()) Pick.Picked(it.getString(0).orEmpty().trim(), it.getString(1).orEmpty().trim()) else Pick.Failed
            } ?: Pick.Failed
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
