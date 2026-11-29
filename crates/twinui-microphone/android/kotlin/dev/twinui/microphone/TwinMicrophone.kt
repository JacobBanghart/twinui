package dev.twinui.microphone

import android.Manifest
import android.annotation.SuppressLint
import android.app.Application
import android.content.Context
import android.content.pm.PackageManager
import android.media.AudioDeviceInfo
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioRecord
import android.media.MediaRecorder
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.Process
import android.util.Log
import androidx.activity.result.contract.ActivityResultContracts
import dev.twinui.runtime.TwinResult
import uniffi.twinui_microphone.MicError
import uniffi.twinui_microphone.MicPermission
import uniffi.twinui_microphone.MicRoute
import uniffi.twinui_microphone.MicrophonePlatform
import uniffi.twinui_microphone.installMicrophonePlatform
import uniffi.twinui_microphone.microphoneEnded
import uniffi.twinui_microphone.microphoneFrame
import uniffi.twinui_microphone.microphonePermissionAnswered
import uniffi.twinui_microphone.microphoneSilenced
import uniffi.twinui_microphone.microphoneStarted
import java.util.concurrent.ConcurrentHashMap

/**
 * twinui-microphone on Android: an AudioRecord (VOICE_RECOGNITION, mono 16-bit) read on a thread
 * of its own, each frame handed to Rust as it's read. A Bluetooth SCO or LE Audio headset is the
 * communication device while it records (Android routes the recording from it), cleared after.
 */
object TwinMicrophone {
    private const val TAG = "twinui-microphone"
    private lateinit var application: Application
    private lateinit var permission: TwinResult<String, Boolean>

    fun install(application: Application) {
        this.application = application
        permission = TwinResult(application, "twinui-microphone-permission", ActivityResultContracts.RequestPermission()) { _, _ ->
            microphonePermissionAnswered(Adapter.permission())
        }
        installMicrophonePlatform(Adapter)
    }

    private val asked get() = application.getSharedPreferences("twinui-microphone", Context.MODE_PRIVATE)

    private object Adapter : MicrophonePlatform {
        private val main = Handler(Looper.getMainLooper())
        private val stopping = ConcurrentHashMap<ULong, Boolean>()

        override fun permission(): MicPermission = when {
            application.checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED -> MicPermission.GRANTED
            asked.getBoolean("asked", false) -> MicPermission.DENIED
            else -> MicPermission.UNDETERMINED
        }

        override fun requestPermission() {
            main.post {
                asked.edit().putBoolean("asked", true).apply()
                if (!permission.launch(Manifest.permission.RECORD_AUDIO)) microphonePermissionAnswered(permission())
            }
        }

        override fun start(session: ULong, sampleRate: UInt, frameSamples: UInt, preferHeadset: Boolean) {
            stopping[session] = false
            Thread({ record(session, sampleRate.toInt(), frameSamples.toInt(), preferHeadset) }, "twinui-microphone").start()
        }

        override fun stop(session: ULong) {
            stopping.computeIfPresent(session) { _, _ -> true }
        }

        @SuppressLint("MissingPermission") // Rust checks it before asking to start.
        private fun record(session: ULong, rate: Int, frameSamples: Int, preferHeadset: Boolean) {
            Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_AUDIO)
            val audio = application.getSystemService(AudioManager::class.java)
            var routed = false
            var error: MicError? = null
            var recorder: AudioRecord? = null
            try {
                var route = MicRoute.BUILT_IN
                if (preferHeadset && Build.VERSION.SDK_INT >= 31) {
                    val headset = audio.availableCommunicationDevices.firstOrNull {
                        it.type == AudioDeviceInfo.TYPE_BLUETOOTH_SCO || it.type == AudioDeviceInfo.TYPE_BLE_HEADSET
                    }
                    if (headset != null && audio.setCommunicationDevice(headset)) {
                        routed = true
                        route = if (headset.type == AudioDeviceInfo.TYPE_BLE_HEADSET) MicRoute.BLE_HEADSET else MicRoute.BLUETOOTH_SCO
                    }
                }
                val minimum = AudioRecord.getMinBufferSize(rate, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT)
                if (minimum <= 0) {
                    error = MicError.Unavailable
                    return
                }
                recorder = AudioRecord(
                    MediaRecorder.AudioSource.VOICE_RECOGNITION, rate, AudioFormat.CHANNEL_IN_MONO,
                    AudioFormat.ENCODING_PCM_16BIT, maxOf(minimum, frameSamples * 2 * 4, rate),
                )
                if (recorder.state != AudioRecord.STATE_INITIALIZED) {
                    error = MicError.Unavailable
                    return
                }
                recorder.startRecording()
                if (recorder.recordingState != AudioRecord.RECORDSTATE_RECORDING) {
                    error = MicError.Failed("the recorder didn't start (another app may be recording)")
                    return
                }
                microphoneStarted(session, route)
                val frame = ByteArray(frameSamples * 2)
                var silenced: Boolean? = null
                var frames = 0
                while (stopping[session] != true) {
                    var filled = 0
                    while (filled < frame.size) {
                        val read = recorder.read(frame, filled, frame.size - filled)
                        if (read <= 0) {
                            error = MicError.Failed("AudioRecord.read returned $read")
                            break
                        }
                        filled += read
                    }
                    if (filled > 0 && !microphoneFrame(session, if (filled == frame.size) frame else frame.copyOf(filled))) break
                    if (error != null) break
                    // Whether the system silences this recorder, now and then (it can change as the app
                    // goes to the background), and at once while it's unknown.
                    if (Build.VERSION.SDK_INT >= 29 && (silenced == null || frames % 16 == 0)) {
                        val now = recorder.activeRecordingConfiguration?.isClientSilenced
                        if (now != null && now != silenced) {
                            silenced = now
                            Log.i(TAG, "silenced=$now")
                            microphoneSilenced(session, now)
                        }
                    }
                    frames++
                }
            } catch (e: Exception) {
                error = if (e is SecurityException) MicError.Denied else MicError.Failed(e.toString())
            } finally {
                runCatching { recorder?.stop() }
                recorder?.release()
                if (routed && Build.VERSION.SDK_INT >= 31) audio.clearCommunicationDevice()
                stopping.remove(session)
                microphoneEnded(session, error)
            }
        }
    }
}
