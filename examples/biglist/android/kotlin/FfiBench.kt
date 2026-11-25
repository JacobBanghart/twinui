// The native half of the FFI cost benchmark (src/ffi.rs, docs/spikes/ffi-cost.md): times loops of
// UniFFI calls (JNA) against the same work as a Kotlin call and as a hand-written JNI call, and
// Rust calling back into Kotlin, then logs one line per probe (tag twinui, "bench ffi").
package dev.twinui.biglist

import android.os.Debug
import android.os.Handler
import android.os.Looper
import android.util.Log
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import java.util.Locale
import kotlin.concurrent.thread
import uniffi.biglist.FfiAsker
import uniffi.biglist.FfiCounter
import uniffi.biglist.FfiSink
import uniffi.biglist.ffiAdd
import uniffi.biglist.ffiAnswer
import uniffi.biglist.ffiDrive
import uniffi.biglist.ffiDriveLabel
import uniffi.biglist.ffiDriveNewThreads
import uniffi.biglist.ffiDriveThread
import uniffi.biglist.ffiLabel
import uniffi.biglist.ffiNoop
import uniffi.biglist.ffiPrepare
import uniffi.biglist.ffiRow
import uniffi.biglist.ffiRows
import uniffi.biglist.ffiRoundTrips
import uniffi.biglist.ffiRowsRustNs
import uniffi.biglist.ffiTakeLabel

/** The floor for a native call: `Java_dev_twinui_biglist_FfiJni_add` in src/ffi.rs, bound by JNI. */
object FfiJni {
    @JvmStatic external fun add(a: Int, b: Int): Int
    @JvmStatic external fun label(): String
    @JvmStatic external fun takeLabel(label: String): Int
    @JvmStatic external fun rowStrings(index: Int): Array<String>
    @JvmStatic external fun drive(sink: JniSink, n: Int, rustThread: Boolean): Long

    /** A Row made from JNI's strings, as a JNI binding's lift would. */
    fun row(index: Int): uniffi.biglist.Row {
        val f = rowStrings(index)
        return uniffi.biglist.Row(f[0], f[1], f[2], f[3], f[4], f[5] == "1")
    }
}

/** What Rust's JNI floor calls back (`ping` is found by name, so R8 must keep it). */
@androidx.annotation.Keep
class JniSink {
    @Volatile var last = 0
    @androidx.annotation.Keep
    fun ping(n: Int) { last = n }
}

/** The same work as a plain Kotlin call (the JIT may inline it: a floor, not a fair rival). */
object FfiKotlin {
    @JvmStatic fun add(a: Int, b: Int): Int = a + b
}

@Composable
fun FfiBench(modifier: Modifier = Modifier) {
    var status by remember { mutableStateOf("FFI: not run") }
    Row(modifier) {
        TextButton(onClick = { FfiBenchRun.start { status = it } }, modifier = Modifier.testTag("ffi-bench")) { Text("FFI") }
        Text(status, modifier = Modifier.testTag("ffi-status"))
    }
}

private const val LABEL = "a label of exactly 32 characters"
private const val BATCHES = 15
private const val BATCH_NS = 20_000_000L

/** A capability adapter's shape: asked from Rust, it answers back into Rust at once. */
private class Asker : FfiAsker {
    override fun ask(id: UInt) = ffiAnswer(id)
}

private class Sink : FfiSink {
    @Volatile var last = 0u
    @Volatile var length = 0
    override fun ping(n: UInt) { last = n }
    override fun label(label: String) { length = label.length }
}

object FfiBenchRun {
    @Volatile private var running = false
    /** Keeps results alive so the JIT can't drop the calls. */
    @Volatile private var sink = 0L

    fun start(done: (String) -> Unit) {
        if (running) return
        running = true
        done("FFI: running")
        thread(name = "ffi-bench") {
            val report = try { run() } catch (e: Throwable) { Log.e("twinui", "bench ffi failed", e); "FFI: failed ($e)" }
            Handler(Looper.getMainLooper()).post { running = false; done(report) }
        }
    }

    private fun stat(key: String): Long = Debug.getRuntimeStat(key)?.toLongOrNull() ?: -1

    private fun line(text: String) = Log.i("twinui", "bench ffi $text")

    private fun fmt(v: Double) = String.format(Locale.US, "%.0f", v)

    /** Times `body(i)` per call: batches of ~20 ms, the median and fastest batch, and JVM bytes allocated per call. */
    private fun probe(name: String, body: (Int) -> Long): Double {
        // Calibrate (and warm up): grow the batch until it takes ~20 ms.
        var count = 1
        while (true) {
            val t = System.nanoTime()
            for (i in 0 until count) sink += body(i)
            if (System.nanoTime() - t >= BATCH_NS || count >= 1 shl 22) break
            count *= 2
        }
        val samples = DoubleArray(BATCHES)
        val gc0 = stat("art.gc.gc-count")
        for (b in 0 until BATCHES) {
            val t = System.nanoTime()
            for (i in 0 until count) sink += body(i)
            samples[b] = (System.nanoTime() - t).toDouble() / count
        }
        val gcs = stat("art.gc.gc-count") - gc0
        // Allocation, untimed: ART counts a thread's allocations when its buffers are flushed, so
        // a GC on each side makes the count exact (includes the lambda's 32-byte Long box).
        Runtime.getRuntime().gc()
        val alloc0 = stat("art.gc.bytes-allocated")
        for (i in 0 until count) sink += body(i)
        Runtime.getRuntime().gc()
        val bytes = (stat("art.gc.bytes-allocated") - alloc0).toDouble() / count
        samples.sort()
        val median = samples[BATCHES / 2]
        line("name=$name ns_med=${fmt(median)} ns_min=${fmt(samples[0])} bytes_per_call=${fmt(bytes)} gcs=$gcs calls=${BATCHES.toLong() * count}")
        return median
    }

    /** Rust times the callbacks (it makes them); `drive(n)` returns the nanoseconds n calls took. */
    private fun callbacks(name: String, n: Int, drive: (UInt) -> ULong): Double {
        drive(n.toUInt())
        val samples = DoubleArray(BATCHES) { drive(n.toUInt()).toDouble() / n }
        samples.sort()
        val median = samples[BATCHES / 2]
        line("name=$name ns_med=${fmt(median)} ns_min=${fmt(samples[0])} calls=${BATCHES.toLong() * n}")
        return median
    }

    private fun run(): String {
        ffiPrepare()
        val counter = FfiCounter()
        val kotlin = probe("kotlin_add") { i -> FfiKotlin.add(i, 1).toLong() }
        val jni = probe("jni_add") { i -> FfiJni.add(i, 1).toLong() }
        probe("jni_string_out") { FfiJni.label().length.toLong() }
        probe("jni_string_in") { FfiJni.takeLabel(LABEL).toLong() }
        probe("jni_row") { i -> FfiJni.row(i % 10_000).title.length.toLong() }
        val noop = probe("uniffi_noop") { ffiNoop(); 0L }
        val add = probe("uniffi_add") { i -> ffiAdd(i.toUInt(), 1u).toLong() }
        probe("uniffi_string_out") { ffiLabel().length.toLong() }
        probe("uniffi_string_in") { ffiTakeLabel(LABEL).toLong() }
        val row = probe("uniffi_row") { i -> ffiRow(i.toUInt()).title.length.toLong() }
        probe("uniffi_method") { counter.bump().toLong() }

        for (n in listOf(1, 10, 100, 1_000, 10_000)) {
            val call = probe("uniffi_rows n=$n") { ffiRows(n.toUInt()).size.toLong() }
            val rust = ffiRowsRustNs(n.toUInt(), 31u).toDouble()
            line("name=rows_split n=$n total_ns=${fmt(call)} rust_clone_lower_ns=${fmt(rust)} crossing_and_lift_ns=${fmt(call - rust)} per_row_ns=${fmt(call / n)}")
        }
        // One row at a time against all at once: what paging rows by index would cost.
        val one = ffiRows(1_000u).size
        line("name=chatty_vs_batched rows=$one one_call_per_row_ns=${fmt(row * one)} one_call_ns=see uniffi_rows n=1000")

        val s = Sink()
        val cb = callbacks("callback_jvm_thread", 20_000) { n -> ffiDrive(s, n) }
        callbacks("callback_label_jvm_thread", 20_000) { n -> ffiDriveLabel(s, n) }
        val cbRust = callbacks("callback_rust_thread", 20_000) { n -> ffiDriveThread(s, n) }
        val js = JniSink()
        callbacks("jni_callback_jvm_thread", 20_000) { n -> FfiJni.drive(js, n.toInt(), false).toULong() }
        callbacks("jni_callback_rust_thread", 20_000) { n -> FfiJni.drive(js, n.toInt(), true).toULong() }
        val asker = Asker()
        callbacks("capability_round_trip_rust_thread", 20_000) { n -> ffiRoundTrips(asker, n) }
        val first = ffiDriveNewThreads(s, 200u).toDouble()
        line("name=callback_new_rust_thread_first_call ns_med=${fmt(first)} threads=200")
        line("done blackhole=$sink")
        return "FFI: jni ${fmt(jni)} · noop ${fmt(noop)} · add ${fmt(add)} · row ${fmt(row)} · cb ${fmt(cb)}/${fmt(cbRust)} ns (kotlin ${fmt(kotlin)})"
    }
}
