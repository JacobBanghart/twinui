package dev.twinui.runtime

import android.content.Context
import android.net.Uri
import android.util.Log
import androidx.annotation.DrawableRes
import androidx.compose.material3.LocalContentColor
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.graphics.painter.Painter
import androidx.compose.ui.graphics.takeOrElse
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.rememberVectorPainter
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.Dp
import coil3.ImageLoader
import coil3.annotation.ExperimentalCoilApi
import coil3.compose.AsyncImage
import coil3.disk.DiskCache
import coil3.memory.MemoryCache
import coil3.network.DeDupeConcurrentRequestStrategy
import coil3.network.NetworkClient
import coil3.network.NetworkFetcher
import coil3.network.NetworkHeaders
import coil3.network.NetworkRequest
import coil3.network.NetworkResponse
import coil3.network.NetworkResponseBody
import coil3.request.ImageRequest
import coil3.size.Scale
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import javax.net.ssl.HttpsURLConnection
import kotlin.math.min
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import okio.Path.Companion.toOkioPath
import okio.buffer
import okio.source

/** What an Image(url:) shows in the picture's place: an asset, or an icon (half its size, centered). */
sealed interface TwinStand {
    class Drawable(@param:DrawableRes val id: Int) : TwinStand

    /** [tint] unspecified: an Icon's color without one (the content color). */
    class Icon(val vector: ImageVector, val tint: Color = Color.Unspecified) : TwinStand
}

/**
 * The screen's Image(url:): a picture from an https: address, cropped to its [size] square,
 * through Coil. It's decoded at the size it's drawn (never the whole picture for a thumbnail),
 * kept in memory and on disk, and found again in memory as a row scrolls back, so it doesn't
 * load or blink again; a row that leaves cancels its load (Coil's painter is forgotten, and that
 * closes the connection). [placeholder] shows while it loads and while [url] is empty; [failure]
 * when it doesn't load, or isn't https:.
 */
@Composable
fun TwinRemoteImage(
    url: String,
    contentDescription: String?,
    size: Dp,
    modifier: Modifier,
    placeholder: TwinStand? = null,
    failure: TwinStand? = placeholder,
) {
    val context = LocalContext.current
    val px = with(LocalDensity.current) { size.roundToPx() }.coerceAtLeast(1)
    val placeholderPainter = placeholder?.let { stand(it) }
    val failurePainter = if (failure === placeholder) placeholderPainter else failure?.let { stand(it) }
    val https = url.startsWith("https://", ignoreCase = true)
    val request = remember(url, px) {
        if (url.isNotEmpty() && !https) Log.w(TAG, "Image(url:) loads https: only, not ${shown(url)}")
        ImageRequest.Builder(context)
            // Empty is Coil's fallback (the placeholder); not https: is an address no fetcher
            // takes, so its error (the failure).
            .data(if (url.isEmpty()) null else if (https) url else NotHttps(url))
            // The size it's shown: Coil decodes no bigger (in powers of two) than it covers.
            .size(px)
            .scale(Scale.FILL)
            // Empty (the placeholder) and not https: (said above) aren't loads that failed.
            .listener(onError = { _, result -> if (https) Log.w(TAG, "Image(url:) didn't load ${shown(url)}: ${result.throwable}") })
            .build()
    }
    AsyncImage(
        model = request,
        contentDescription = contentDescription,
        imageLoader = TwinImages.loader(context),
        modifier = modifier,
        placeholder = placeholderPainter,
        error = failurePainter,
        fallback = placeholderPainter,
        contentScale = ContentScale.Crop,
    )
}

private const val TAG = "twinui"

/** An address Image(url:) won't load: one of its own per address, so a change is a new request. */
private data class NotHttps(val url: String)

/** An address for the log, without its query (which may hold a token). */
private fun shown(url: String): String = url.substringBefore('?')

@Composable
private fun stand(stand: TwinStand): Painter = when (stand) {
    is TwinStand.Drawable -> painterResource(stand.id)
    is TwinStand.Icon -> {
        val vector = rememberVectorPainter(stand.vector)
        val tint = stand.tint.takeOrElse { LocalContentColor.current }
        remember(vector, tint) { CenteredPainter(vector, tint) }
    }
}

/** An icon at half the box, centered and tinted: it has no size of its own, so it fills the box. */
private class CenteredPainter(private val icon: Painter, private val tint: Color) : Painter() {
    private val filter = if (tint.isSpecified) ColorFilter.tint(tint) else null

    override val intrinsicSize: Size get() = Size.Unspecified

    override fun DrawScope.onDraw() {
        val side = min(size.width, size.height) / 2
        translate((size.width - side) / 2, (size.height - side) / 2) {
            with(icon) { draw(Size(side, side), colorFilter = filter) }
        }
    }
}

/** The app's one loader: a quarter of the app's memory, and 250 MB of disk in its cache directory. */
@OptIn(ExperimentalCoilApi::class)
internal object TwinImages {
    @Volatile private var loader: ImageLoader? = null

    fun loader(context: Context): ImageLoader = loader ?: synchronized(this) {
        loader ?: build(context.applicationContext).also { loader = it }
    }

    private fun build(context: Context): ImageLoader = ImageLoader.Builder(context)
        .components {
            // Two rows with one address wait for one download.
            add(NetworkFetcher.Factory(networkClient = { TwinImageClient }, concurrentRequestStrategy = { DeDupeConcurrentRequestStrategy() }))
        }
        .memoryCache { MemoryCache.Builder().maxSizePercent(context, 0.25).build() }
        .diskCache { DiskCache.Builder().directory(context.cacheDir.resolve("twinui_images").toOkioPath()).maxSizeBytes(250L * 1024 * 1024).build() }
        .build()
}

/**
 * Coil's network over HttpURLConnection, as twinui-http's platform client (no OkHttp): the
 * network security config's pins hold, cleartext is refused, and a redirect never leaves https:
 * (HttpURLConnection doesn't follow one to another protocol; Coil fails on the 3xx).
 */
private object TwinImageClient : NetworkClient {
    override suspend fun <T> executeRequest(request: NetworkRequest, block: suspend (NetworkResponse) -> T): T = coroutineScope {
        val connection = URL(request.url).openConnection() as HttpURLConnection
        if (connection !is HttpsURLConnection) throw IOException("not https: ${Uri.parse(request.url).scheme}")
        var done = false
        // Cancelled (its row left the screen): closing the connection ends a read waiting on it.
        val closer = launch(start = CoroutineStart.UNDISPATCHED) {
            try {
                awaitCancellation()
            } finally {
                if (!done) connection.disconnect()
            }
        }
        try {
            withContext(Dispatchers.IO) {
                connection.connectTimeout = 15_000
                connection.readTimeout = 30_000
                connection.requestMethod = request.method
                for ((name, values) in request.headers.asMap()) {
                    values.forEach { connection.addRequestProperty(name, it) }
                }
                val sent = System.currentTimeMillis()
                val code = connection.responseCode
                val headers = NetworkHeaders.Builder().apply {
                    for ((name, values) in connection.headerFields) {
                        if (name != null) values.forEach { add(name, it) }
                    }
                }.build()
                val stream = if (code >= 400) connection.errorStream else connection.inputStream
                block(
                    NetworkResponse(
                        code = code,
                        requestMillis = sent,
                        responseMillis = System.currentTimeMillis(),
                        headers = headers,
                        body = stream?.let { NetworkResponseBody(it.source().buffer()) },
                        delegate = connection,
                    ),
                )
            }
        } finally {
            // Read to the end (or closed by Coil): the connection goes back to the pool.
            done = true
            closer.cancel()
        }
    }
}
