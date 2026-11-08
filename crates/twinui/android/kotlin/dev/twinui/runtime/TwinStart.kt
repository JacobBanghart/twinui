package dev.twinui.runtime

import android.os.Handler
import android.os.Looper
import android.os.Process
import android.os.Trace
import java.util.concurrent.CountDownLatch

/**
 * The app's `start` (twinui.toml) off the main thread, with `start-in-background = true`: the
 * generated application class begins it after the capabilities are installed, and the main
 * thread goes on to create the activity and its window meanwhile. What touches the app waits for
 * it: the activity before its first screen composes ([await]), a link or a tapped notification,
 * an activity result, a configuration change ([afterStart]), what Rust or an adapter posts to
 * the main thread ([post]), and the capabilities' receivers and services. Without a background
 * start, each of these is what it was: now, or posted.
 *
 * What waited runs on the main thread in the order it came, after the start and before the first
 * screen, as it would have after a start on the main thread.
 */
object TwinStart {
    private val main = Handler(Looper.getMainLooper())
    private val lock = Any()

    /** Set while a background start hasn't finished on the main thread: what waits for it. */
    private var waiting: ArrayList<() -> Unit>? = null
    @Volatile private var running: CountDownLatch? = null
    @Volatile private var failure: Throwable? = null

    /** The generated application class, on the main thread: runs [start] on a thread of its own. */
    fun begin(start: () -> Unit) {
        synchronized(lock) { waiting = ArrayList() }
        val done = CountDownLatch(1)
        running = done
        Thread({
            // As urgent as the UI: the first screen waits for it.
            Process.setThreadPriority(Process.THREAD_PRIORITY_DISPLAY)
            Trace.beginSection("twinui start")
            try {
                start()
            } catch (t: Throwable) {
                failure = t
            } finally {
                Trace.endSection()
            }
            done.countDown()
            // What waited runs even if nothing on the main thread waits for the start itself.
            main.post(::finish)
        }, "twinui-start").start()
    }

    /**
     * Blocks until the start has finished (at once if there's none, or it has), then on the main
     * thread runs what waited for it. A start that threw throws here.
     */
    fun await() {
        running?.takeIf { it.count > 0 }?.let {
            Trace.beginSection("twinui start: waiting")
            it.await()
            Trace.endSection()
        }
        if (Looper.myLooper() === Looper.getMainLooper()) finish() else failure?.let(::fail)
    }

    /** On the main thread: [action] now, or after the start if one is running. */
    fun afterStart(action: () -> Unit) {
        synchronized(lock) { waiting?.let { it += action; return } }
        action()
    }

    /** From any thread: [action] later on the main thread, and after the start if one is running. */
    fun post(action: () -> Unit) {
        synchronized(lock) { waiting?.let { it += action; return } }
        main.post(action)
    }

    /** On the main thread, once the start is done: what waited, until nothing more does. */
    private fun finish() {
        failure?.let(::fail)
        while (true) {
            val batch = synchronized(lock) {
                val batch = waiting ?: return
                if (batch.isEmpty()) {
                    waiting = null
                    return
                }
                waiting = ArrayList()
                batch
            }
            batch.forEach { it() }
        }
    }

    private fun fail(cause: Throwable): Nothing = throw RuntimeException("The app's start failed", cause)
}
