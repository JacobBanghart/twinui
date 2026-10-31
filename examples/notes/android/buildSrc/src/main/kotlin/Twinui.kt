import org.gradle.api.DefaultTask
import org.gradle.api.GradleException
import org.gradle.api.file.ConfigurableFileCollection
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.provider.ListProperty
import org.gradle.api.provider.Property
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.InputFiles
import org.gradle.api.tasks.Internal
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.PathSensitive
import org.gradle.api.tasks.PathSensitivity
import org.gradle.api.tasks.TaskAction
import java.io.File

/**
 * Runs a command from the Rust workspace at low priority. Cargo does its own up-to-date
 * checks, so these always run; what they write is hashed by the tasks downstream.
 */
abstract class RustTask : DefaultTask() {
    @get:Internal abstract val workspace: DirectoryProperty

    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    init {
        outputs.upToDateWhen { false }
    }

    protected fun run(vararg command: String) {
        val process = ProcessBuilder(listOf("nice", "-n", "10") + command.toList())
            .directory(workspace.get().asFile)
            .redirectErrorStream(true)
            .start()
        val log = process.inputStream.bufferedReader().readText()
        if (process.waitFor() != 0) throw GradleException("${command.joinToString(" ")} failed:\n$log")
        logger.info(log)
    }
}

/** For this machine: the library uniffi-bindgen reads, uniffi-bindgen and twinui-gen. */
abstract class CargoHostBuild : RustTask() {
    @get:Input abstract val crate: Property<String>

    @TaskAction
    fun build() = run("cargo", "build", "-p", crate.get(), "-p", "uniffi-bindgen", "-p", "twinui-gen")
}

/** `cargo ndk`: lib<crate>.so for each ABI under outputDir/<abi>/. */
abstract class CargoNdkBuild : RustTask() {
    @get:Input abstract val crate: Property<String>

    @get:Input abstract val abis: ListProperty<String>

    @get:OutputDirectory abstract val outputDir: DirectoryProperty

    @TaskAction
    fun build() {
        val targets = abis.get().flatMap { listOf("-t", it) }
        run("cargo", "ndk", *targets.toTypedArray(), "-o", outputDir.get().asFile.path, "build", "-p", crate.get(), "--release")
    }
}

/**
 * The Kotlin the app compiles from the Rust crate: UniFFI's bindings (from the host library's
 * metadata) and twinui-gen's screens and runtime (from the crate's screen! macros).
 */
abstract class GenerateKotlin : RustTask() {
    @get:Input abstract val targetDir: Property<String>

    @get:Input abstract val library: Property<String>

    @get:Input abstract val crateSrc: Property<String>

    @get:Input abstract val screensPackage: Property<String>

    @get:Input abstract val bindingsPackage: Property<String>

    @get:OutputDirectory abstract val outputDir: DirectoryProperty

    @TaskAction
    fun generate() {
        val out: File = outputDir.get().asFile
        out.deleteRecursively()
        out.mkdirs()
        val bin = targetDir.get() + "/debug"
        val lib = library.get()
        run("$bin/uniffi-bindgen", "generate", "--library", "$bin/lib$lib.so", "--language", "kotlin", "--no-format", "--out-dir", out.path)
        run(
            "$bin/twinui-gen", "--src", crateSrc.get(), "--kotlin", out.path,
            "--kotlin-package", screensPackage.get(), "--bindings-package", bindingsPackage.get(), "--library", lib,
        )
    }
}
