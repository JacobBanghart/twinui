package dev.twinui.runtime

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import uniffi.twinui.NavigationObserver
import uniffi.twinui.navigationObserve
import uniffi.twinui.navigationStack
import uniffi.twinui.navigationStart

/** The Rust navigation stack as Compose state; the generated TwinNavHost shows its top. */
object TwinNavigation : NavigationObserver {
    var stack: List<String> by mutableStateOf(emptyList())
        private set

    private var observing = false

    /** At launch: the app's root, unless Rust has a stack already (the activity was recreated). */
    fun start(root: String) {
        if (!observing) {
            navigationObserve(this)
            observing = true
        }
        navigationStart(root)
        stack = navigationStack()
    }

    override fun changed(stack: List<String>) {
        this.stack = stack
    }
}
