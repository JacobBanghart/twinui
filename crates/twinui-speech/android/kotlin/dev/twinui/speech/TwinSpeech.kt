package dev.twinui.speech

import android.app.Application
import android.media.AudioAttributes
import android.media.AudioDeviceInfo
import android.media.AudioManager
import android.media.ToneGenerator
import android.os.Bundle
import android.os.Handler
import android.os.HandlerThread
import android.speech.tts.TextToSpeech
import android.speech.tts.UtteranceProgressListener
import android.util.Log
import uniffi.twinui_speech.SpeechEnd
import uniffi.twinui_speech.SpeechPlatform
import uniffi.twinui_speech.SpeechTone
import uniffi.twinui_speech.installSpeechPlatform
import uniffi.twinui_speech.speechFinished
import java.io.File
import java.util.Locale

/**
 * twinui-speech on Android: one TextToSpeech for the app, started on first use (or warm_up), each
 * sentence an utterance `<id>:<index>`; the last one's end is the speech's. Calls wait on the
 * adapter's own thread for the engine to be ready, never on the main thread.
 */
object TwinSpeech {
    private const val TAG = "twinui-speech"
    private lateinit var application: Application

    fun install(application: Application) {
        this.application = application
        installSpeechPlatform(Adapter)
    }

    private object Adapter : SpeechPlatform {
        /** Where the engine is used: its callbacks come on binder threads, and it isn't thread-safe. */
        private val worker = Handler(HandlerThread("twinui-speech").apply { start() }.looper)
        private var tts: TextToSpeech? = null
        /** null while starting; then whether it started. */
        private var ready: Boolean? = null
        private val pending = ArrayList<() -> Unit>()
        /** The utterance count of each speech, by id. */
        private val lastIndex = HashMap<ULong, Int>()

        /** Runs [work] on the worker once the engine has started (whether or not it could). */
        private fun withEngine(work: (TextToSpeech?) -> Unit) {
            worker.post {
                when (ready) {
                    true -> work(tts)
                    false -> work(null)
                    null -> {
                        pending.add { work(if (ready == true) tts else null) }
                        if (tts == null) start()
                    }
                }
            }
        }

        private fun start() {
            tts = TextToSpeech(application) { status ->
                worker.post {
                    ready = status == TextToSpeech.SUCCESS
                    if (ready != true) Log.w(TAG, "TextToSpeech didn't start: $status")
                    tts?.setAudioAttributes(
                        AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_ASSISTANT)
                            .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH).build(),
                    )
                    tts?.setOnUtteranceProgressListener(Progress)
                    val waiting = ArrayList(pending)
                    pending.clear()
                    waiting.forEach { it() }
                }
            }
        }

        /** The id and index of `<id>:<index>`, or of `file:<id>`. */
        private fun parse(utterance: String): Pair<ULong, Int>? {
            if (utterance.startsWith("file:")) return utterance.removePrefix("file:").toULongOrNull()?.let { it to -1 }
            val (id, index) = utterance.split(':').takeIf { it.size == 2 } ?: return null
            return (id.toULongOrNull() ?: return null) to (index.toIntOrNull() ?: return null)
        }

        private object Progress : UtteranceProgressListener() {
            override fun onStart(utterance: String) = Unit

            override fun onDone(utterance: String) {
                val (id, index) = parse(utterance) ?: return
                worker.post {
                    if (index == -1) return@post speechFinished(id, SpeechEnd.Done)
                    if (lastIndex[id] == index) {
                        lastIndex.remove(id)
                        speechFinished(id, SpeechEnd.Done)
                    }
                }
            }

            @Deprecated("Deprecated in Java")
            override fun onError(utterance: String) = onError(utterance, TextToSpeech.ERROR)

            override fun onError(utterance: String, code: Int) {
                val (id, _) = parse(utterance) ?: return
                worker.post {
                    lastIndex.remove(id)
                    speechFinished(id, SpeechEnd.Failed("TextToSpeech error $code"))
                }
            }

            override fun onStop(utterance: String, interrupted: Boolean) {
                val (id, _) = parse(utterance) ?: return
                worker.post {
                    if (lastIndex.remove(id) != null) speechFinished(id, SpeechEnd.Stopped)
                }
            }
        }

        /** Sets the language; false when the voice hasn't it. Empty: the phone's. */
        private fun language(tts: TextToSpeech, tag: String): Boolean {
            val locale = if (tag.isEmpty()) Locale.getDefault() else Locale.forLanguageTag(tag)
            val result = tts.setLanguage(locale)
            return result != TextToSpeech.LANG_MISSING_DATA && result != TextToSpeech.LANG_NOT_SUPPORTED
        }

        override fun speak(id: ULong, sentences: List<String>, language: String, rate: Float) {
            withEngine { tts ->
                if (tts == null) return@withEngine speechFinished(id, SpeechEnd.Unavailable)
                if (!language(tts, language)) return@withEngine speechFinished(id, SpeechEnd.LanguageUnavailable)
                tts.setSpeechRate(rate)
                lastIndex[id] = sentences.lastIndex
                sentences.forEachIndexed { i, sentence ->
                    val queued = tts.speak(sentence, if (i == 0) TextToSpeech.QUEUE_FLUSH else TextToSpeech.QUEUE_ADD, Bundle(), "$id:$i")
                    if (queued != TextToSpeech.SUCCESS) {
                        lastIndex.remove(id)
                        return@withEngine speechFinished(id, SpeechEnd.Failed("TextToSpeech.speak returned $queued"))
                    }
                }
            }
        }

        override fun stopSpeaking() {
            withEngine { it?.stop() }
        }

        override fun warmUp() {
            withEngine { }
        }

        override fun synthesize(id: ULong, text: String, path: String, language: String) {
            withEngine { tts ->
                if (tts == null) return@withEngine speechFinished(id, SpeechEnd.Unavailable)
                if (!language(tts, language)) return@withEngine speechFinished(id, SpeechEnd.LanguageUnavailable)
                val file = File(path)
                file.parentFile?.mkdirs()
                val queued = tts.synthesizeToFile(text, Bundle(), file, "file:$id")
                if (queued != TextToSpeech.SUCCESS) speechFinished(id, SpeechEnd.Failed("synthesizeToFile returned $queued"))
            }
        }

        override fun headsetConnected(): Boolean =
            application.getSystemService(AudioManager::class.java).getDevices(AudioManager.GET_DEVICES_OUTPUTS).any { it.type in HEADSETS }

        override fun playTone(tone: SpeechTone) {
            val (volume, kind, ms) = when (tone) {
                SpeechTone.START -> Triple(80, ToneGenerator.TONE_PROP_BEEP, 150)
                SpeechTone.END -> Triple(60, ToneGenerator.TONE_PROP_ACK, 300)
            }
            runCatching {
                val generator = ToneGenerator(AudioManager.STREAM_MUSIC, volume)
                generator.startTone(kind, ms)
                worker.postDelayed({ generator.release() }, ms + 200L)
            }.onFailure { Log.w(TAG, "no tone: $it") }
        }

        private val HEADSETS = setOf(
            AudioDeviceInfo.TYPE_BLUETOOTH_A2DP, AudioDeviceInfo.TYPE_BLUETOOTH_SCO, AudioDeviceInfo.TYPE_BLE_HEADSET,
            AudioDeviceInfo.TYPE_WIRED_HEADSET, AudioDeviceInfo.TYPE_WIRED_HEADPHONES, AudioDeviceInfo.TYPE_USB_HEADSET,
        )
    }
}
