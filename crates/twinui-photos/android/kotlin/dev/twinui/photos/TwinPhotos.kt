package dev.twinui.photos

import android.app.Application
import android.content.Context
import android.content.SharedPreferences
import android.graphics.Bitmap
import android.net.Uri
import android.os.Handler
import android.os.Looper
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import com.canhub.cropper.CropImageContract
import com.canhub.cropper.CropImageContractOptions
import com.canhub.cropper.CropImageOptions
import com.canhub.cropper.CropImageView
import dev.twinui.runtime.TwinResult
import java.io.File
import uniffi.twinui_photos.Photo
import uniffi.twinui_photos.PhotosPlatform
import uniffi.twinui_photos.PickOptions
import uniffi.twinui_photos.Source
import uniffi.twinui_photos.installPhotosPlatform
import uniffi.twinui_photos.photosPicked

/**
 * twinui-photos on Android: the photo picker (or the cropper's camera), then a square crop. Each
 * step is a [TwinResult], so an answer that comes back after the activity was recreated (the
 * camera app rotated) still arrives.
 */
object TwinPhotos {
    private lateinit var crop: TwinResult<CropImageContractOptions, CropImageView.CropResult>
    private lateinit var library: TwinResult<PickVisualMediaRequest, Uri?>

    private lateinit var kept: SharedPreferences

    /**
     * The pick that's showing's options, for the cropper the library's answer starts: on disk, as
     * that answer may come to a new process (the OS ended the app while the picker was up).
     */
    private var pending: PickOptions
        get() = kept.getLong(MAX_SIDE, -1).let { PickOptions(if (it < 0) null else it.toUInt()) }
        set(options) = kept.edit().putLong(MAX_SIDE, options.maxSide?.toLong() ?: -1).apply()

    private const val MAX_SIDE = "max-side"

    fun install(application: Application) {
        kept = application.getSharedPreferences("twinui-photos", Context.MODE_PRIVATE)
        crop = TwinResult(application, "twinui-photos-crop", CropImageContract()) { activity, result ->
            val cropped = result.uriContent
            when {
                // The copy is disk work: off the main thread (the answer reaches Rust from any thread).
                cropped != null -> {
                    val context = activity.applicationContext
                    Thread({ photosPicked(copy(context, cropped)?.let { Photo.Picked(it) } ?: Photo.Failed) }, "twinui-photos").start()
                }
                result.error != null -> photosPicked(Photo.Failed)
                else -> photosPicked(Photo.Cancelled)
            }
        }
        library = TwinResult(application, "twinui-photos-library", ActivityResultContracts.PickVisualMedia()) { activity, uri ->
            if (uri == null) {
                photosPicked(Photo.Cancelled)
            } else if (!crop.launch(CropImageContractOptions(uri, cropOptions(pending)), activity)) {
                photosPicked(Photo.Failed)
            }
        }
        installPhotosPlatform(Adapter)
    }

    /**
     * expo-image-picker's allowsEditing, aspect 1:1, quality 0.8; scaled down to fit max_side
     * (the cropper decodes, scales and writes off the main thread).
     */
    private fun cropOptions(pick: PickOptions) = CropImageOptions().apply {
        aspectRatioX = 1
        aspectRatioY = 1
        fixAspectRatio = true
        initialCropWindowPaddingRatio = 0f
        outputCompressFormat = Bitmap.CompressFormat.JPEG
        outputCompressQuality = 80
        pick.maxSide?.let { side ->
            outputRequestWidth = side.toInt()
            outputRequestHeight = side.toInt()
            outputRequestSizeOptions = CropImageView.RequestSizeOptions.RESIZE_INSIDE
        }
    }

    private object Adapter : PhotosPlatform {
        private val main = Handler(Looper.getMainLooper())

        override fun pick(source: Source, options: PickOptions) {
            pending = options
            main.post {
                val started = when (source) {
                    Source.LIBRARY -> library.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
                    // The cropper takes the picture itself (through its own file provider).
                    Source.CAMERA -> crop.launch(
                        CropImageContractOptions(
                            null,
                            cropOptions(options).apply {
                                imageSourceIncludeCamera = true
                                imageSourceIncludeGallery = false
                            },
                        ),
                    )
                }
                if (!started) photosPicked(Photo.Failed)
            }
        }
    }

    /** The cropped image, copied into a temporary file the app then keeps. */
    private fun copy(context: Context, source: Uri): String? = runCatching {
        val dest = File(context.cacheDir, "twinui_photo_${System.currentTimeMillis()}.jpg")
        context.contentResolver.openInputStream(source)!!.use { input -> dest.outputStream().use { input.copyTo(it) } }
        dest.absolutePath
    }.getOrNull()
}
