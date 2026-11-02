package dev.twinui.photos

import android.app.Application
import android.content.Context
import android.graphics.Bitmap
import android.net.Uri
import android.os.Handler
import android.os.Looper
import androidx.activity.ComponentActivity
import androidx.activity.result.ActivityResultLauncher
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import com.canhub.cropper.CropImageContract
import com.canhub.cropper.CropImageContractOptions
import com.canhub.cropper.CropImageOptions
import dev.twinui.runtime.TwinRuntime
import java.io.File
import uniffi.twinui_photos.Photo
import uniffi.twinui_photos.PhotosPlatform
import uniffi.twinui_photos.Source
import uniffi.twinui_photos.installPhotosPlatform
import uniffi.twinui_photos.photosPicked

/** twinui-photos on Android: the photo picker (or the cropper's camera), then a square crop. */
object TwinPhotos {
    fun install(application: Application) {
        installPhotosPlatform(Adapter)
    }

    private object Adapter : PhotosPlatform {
        private val main = Handler(Looper.getMainLooper())

        override fun pick(source: Source) {
            main.post {
                val activity = TwinRuntime.activity as? ComponentActivity ?: return@post photosPicked(Photo.Failed)
                val registry = activity.activityResultRegistry
                // Registered for one use each and dropped after: this runs outside any composition.
                lateinit var crop: ActivityResultLauncher<CropImageContractOptions>
                crop = registry.register("twinui-photos-crop", CropImageContract()) { result ->
                    crop.unregister()
                    val cropped = result.uriContent
                    if (cropped == null) {
                        photosPicked(if (result.error != null) Photo.Failed else Photo.Cancelled)
                    } else {
                        photosPicked(copy(activity, cropped)?.let { Photo.Picked(it) } ?: Photo.Failed)
                    }
                }
                // expo-image-picker's allowsEditing, aspect 1:1, quality 0.8.
                val options = CropImageOptions().apply {
                    aspectRatioX = 1
                    aspectRatioY = 1
                    fixAspectRatio = true
                    initialCropWindowPaddingRatio = 0f
                    outputCompressFormat = Bitmap.CompressFormat.JPEG
                    outputCompressQuality = 80
                }
                when (source) {
                    Source.LIBRARY -> {
                        lateinit var library: ActivityResultLauncher<PickVisualMediaRequest>
                        library = registry.register("twinui-photos-library", ActivityResultContracts.PickVisualMedia()) { uri ->
                            library.unregister()
                            if (uri == null) {
                                crop.unregister()
                                photosPicked(Photo.Cancelled)
                            } else {
                                crop.launch(CropImageContractOptions(uri, options))
                            }
                        }
                        library.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
                    }
                    // The cropper takes the picture itself (through its own file provider).
                    Source.CAMERA -> crop.launch(
                        CropImageContractOptions(
                            null,
                            options.apply {
                                imageSourceIncludeCamera = true
                                imageSourceIncludeGallery = false
                            },
                        ),
                    )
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
}
