package dev.twinui.photos

import android.app.Application
import android.content.Context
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

    fun install(application: Application) {
        crop = TwinResult(application, "twinui-photos-crop", CropImageContract()) { activity, result ->
            val cropped = result.uriContent
            when {
                cropped != null -> photosPicked(copy(activity, cropped)?.let { Photo.Picked(it) } ?: Photo.Failed)
                result.error != null -> photosPicked(Photo.Failed)
                else -> photosPicked(Photo.Cancelled)
            }
        }
        library = TwinResult(application, "twinui-photos-library", ActivityResultContracts.PickVisualMedia()) { activity, uri ->
            if (uri == null) {
                photosPicked(Photo.Cancelled)
            } else if (!crop.launch(CropImageContractOptions(uri, options()), activity)) {
                photosPicked(Photo.Failed)
            }
        }
        installPhotosPlatform(Adapter)
    }

    /** expo-image-picker's allowsEditing, aspect 1:1, quality 0.8. */
    private fun options() = CropImageOptions().apply {
        aspectRatioX = 1
        aspectRatioY = 1
        fixAspectRatio = true
        initialCropWindowPaddingRatio = 0f
        outputCompressFormat = Bitmap.CompressFormat.JPEG
        outputCompressQuality = 80
    }

    private object Adapter : PhotosPlatform {
        private val main = Handler(Looper.getMainLooper())

        override fun pick(source: Source) {
            main.post {
                val started = when (source) {
                    Source.LIBRARY -> library.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
                    // The cropper takes the picture itself (through its own file provider).
                    Source.CAMERA -> crop.launch(
                        CropImageContractOptions(
                            null,
                            options().apply {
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
