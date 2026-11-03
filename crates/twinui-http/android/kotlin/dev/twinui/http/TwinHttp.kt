package dev.twinui.http

import android.app.Application
import android.content.Context
import android.os.SystemClock
import android.util.Log
import java.io.IOException
import java.io.InputStream
import java.net.ConnectException
import java.net.HttpURLConnection
import java.net.NoRouteToHostException
import java.net.SocketTimeoutException
import java.net.URL
import java.net.UnknownHostException
import java.net.UnknownServiceException
import java.util.concurrent.Executors
import javax.net.ssl.SSLException
import uniffi.twinui_http.Header
import uniffi.twinui_http.HttpAnswer
import uniffi.twinui_http.HttpError
import uniffi.twinui_http.HttpPlatform
import uniffi.twinui_http.Request
import uniffi.twinui_http.Response
import uniffi.twinui_http.installHttpPlatform

/**
 * twinui-http on Android: HttpURLConnection (the platform's own, no dependency), on a small
 * thread pool. It honours the network security config (cleartext, pins, user CAs) and the
 * system proxy. OkHttp would add HTTP/2, a cache and CertificatePinner for ~0.3 MB of dex.
 */
object TwinHttp {
    fun install(application: Application) {
        installHttpPlatform(Adapter)
        // The Rust client's platform verifier (the platform-verifier feature) reaches Android's
        // TrustManager through the JVM; without the feature the library has no initVerifier.
        try {
            initVerifier(application)
        } catch (_: UnsatisfiedLinkError) {
        }
    }

    @JvmStatic
    private external fun initVerifier(context: Context)

    private object Adapter : HttpPlatform {
        private val pool = Executors.newFixedThreadPool(4) { Thread(it, "twinui-http") }

        override fun send(request: Request, answer: HttpAnswer) {
            pool.execute {
                answer.use {
                    val response = try {
                        exchange(request)
                    } catch (e: Exception) {
                        it.fail(error(e))
                        return@use
                    }
                    // What crossing UniFFI costs: the body is copied into a RustBuffer and read
                    // out into a Vec<u8>.
                    val start = SystemClock.elapsedRealtimeNanos()
                    it.respond(response)
                    val micros = (SystemClock.elapsedRealtimeNanos() - start) / 1000
                    Log.i("twinui-http", "respond: ${response.body.size} bytes into Rust in $micros µs")
                }
            }
        }

        private fun exchange(request: Request): Response {
            val connection = URL(request.url).openConnection() as HttpURLConnection
            try {
                connection.requestMethod = request.method
                connection.connectTimeout = request.timeoutMs.toInt()
                connection.readTimeout = request.timeoutMs.toInt()
                for (header in request.headers) connection.addRequestProperty(header.name, header.value)
                if (request.body.isNotEmpty()) {
                    connection.doOutput = true
                    connection.setFixedLengthStreamingMode(request.body.size)
                    connection.outputStream.use { it.write(request.body) }
                }
                val status = connection.responseCode
                val headers = connection.headerFields.flatMap { (name, values) ->
                    // The status line comes back under a null name.
                    if (name == null) emptyList() else values.map { Header(name, it) }
                }
                val stream: InputStream? = if (status >= 400) connection.errorStream else connection.inputStream
                val body = stream?.use { it.readBytes() } ?: ByteArray(0)
                return Response(status.toUShort(), headers, body)
            } finally {
                connection.disconnect()
            }
        }

        private fun error(e: Exception): HttpError = when (e) {
            is SocketTimeoutException -> HttpError.Timeout
            is UnknownHostException, is ConnectException, is NoRouteToHostException ->
                HttpError.Unreachable(e.toString())
            is SSLException -> HttpError.Tls(e.toString())
            // Cleartext to a host the network security config doesn't allow (an IOException
            // saying so on Android 9 and later).
            is UnknownServiceException -> HttpError.NotPermitted(e.toString())
            is IOException if e.message?.startsWith("Cleartext HTTP traffic") == true -> HttpError.NotPermitted(e.toString())
            // No INTERNET permission.
            is SecurityException -> HttpError.NotPermitted(e.toString())
            is IOException -> HttpError.Other(e.toString())
            else -> HttpError.Other(e.toString())
        }
    }
}
