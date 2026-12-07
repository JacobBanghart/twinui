package dev.twinui.runtime

import android.graphics.BitmapFactory
import android.net.Uri
import androidx.compose.foundation.Image
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/**
 * The screen's Photo: a picture from a file (a path or a file:// URI), decoded off the main
 * thread at no more than twice [maxPx] across, filling its frame. Nothing while it's empty or
 * doesn't load.
 */
@Composable
fun TwinPhoto(path: String, contentDescription: String?, modifier: Modifier, maxPx: Int = 1024) {
    var bitmap by remember(path) { mutableStateOf<ImageBitmap?>(null) }
    LaunchedEffect(path) {
        bitmap = if (path.isEmpty()) null else withContext(Dispatchers.IO) { decode(path, maxPx) }
    }
    bitmap?.let { Image(it, contentDescription, modifier, contentScale = ContentScale.Crop) }
}

private fun decode(path: String, maxPx: Int): ImageBitmap? = runCatching {
    val file = if (path.startsWith("file:")) Uri.parse(path).path ?: return null else path
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    BitmapFactory.decodeFile(file, bounds)
    var sample = 1
    while (bounds.outWidth / (sample * 2) >= maxPx && bounds.outHeight / (sample * 2) >= maxPx) sample *= 2
    BitmapFactory.decodeFile(file, BitmapFactory.Options().apply { inSampleSize = sample })?.asImageBitmap()
}.getOrNull()
