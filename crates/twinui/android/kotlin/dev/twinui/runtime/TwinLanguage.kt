package dev.twinui.runtime

import android.app.LocaleManager
import android.content.Context
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.LocaleList
import androidx.compose.runtime.mutableIntStateOf
import uniffi.twinui.LanguagePlatform
import uniffi.twinui.languagePlatform
import uniffi.twinui.languageRestore
import uniffi.twinui.translate

/**
 * twinui::i18n on Android. The app's language is the OS's per-app language on Android 13 and up
 * (LocaleManager: Settings › Apps › the app › Language shows it, and it outlasts the process);
 * the configuration change it makes reaches Rust through [TwinRuntime]. Before 13 the choice is
 * kept here and handed to Rust at start. [revision] moves with every change of language, so
 * [translated] text re-renders.
 */
object TwinLanguage {
    val revision = mutableIntStateOf(0)
    private val main = Handler(Looper.getMainLooper())
    private const val PREFS = "twinui.language"

    fun install(context: Context) {
        if (Build.VERSION.SDK_INT < 33) {
            context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).getString("language", null)?.let { languageRestore(it) }
        }
        languagePlatform(Adapter(context.applicationContext))
    }

    private class Adapter(private val context: Context) : LanguagePlatform {
        override fun setAppLanguage(language: String?): Boolean {
            if (Build.VERSION.SDK_INT >= 33) {
                val locales = if (language == null) LocaleList.getEmptyLocaleList() else LocaleList.forLanguageTags(language)
                main.post { context.getSystemService(LocaleManager::class.java).applicationLocales = locales }
                return true
            }
            context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().apply {
                if (language == null) remove("language") else putString("language", language)
            }.apply()
            return false
        }

        override fun changed(revision: UInt) {
            main.post { TwinLanguage.revision.intValue = revision.toInt() }
        }
    }
}

/** A view's static `t("ns:key")`: read again when the language changes. */
fun translated(key: String): String {
    TwinLanguage.revision.intValue
    return translate(key)
}
