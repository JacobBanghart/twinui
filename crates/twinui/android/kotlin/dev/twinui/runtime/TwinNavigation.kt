package dev.twinui.runtime

import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import uniffi.twinui.NavigationHost
import uniffi.twinui.NavigationState
import uniffi.twinui.navigationDeclareTabs
import uniffi.twinui.navigationHost
import uniffi.twinui.navigationRestore
import uniffi.twinui.navigationStart
import uniffi.twinui.navigationState

/**
 * The Rust navigation as Compose state; the generated TwinNavHost shows the root stack's top,
 * and a tab screen's TwinTabs its chosen tab's. Each entry is a key: the screen's name, `#`,
 * and what tells two visits apart (`Contact#7`).
 */
object TwinNavigation : NavigationHost {
    var state: NavigationState by mutableStateOf(NavigationState(emptyList(), emptyList(), "", false))
        private set

    /** The names of the screens showing, root first. */
    val stack: List<String>
        get() {
            val state = state
            val bar = state.tabs.firstOrNull { it.key == state.stack.lastOrNull() }
            val keys = state.stack + (bar?.stacks?.get(bar.selected.toInt()) ?: emptyList())
            return keys.map(::screenOf)
        }

    private var observing = false

    /**
     * At launch: each tab screen's tabs, then what the platform saved (the OS ended the app in
     * the background), then the app's root, unless Rust has a stack already (the activity was
     * recreated while the process lived).
     */
    fun start(root: String, tabs: Map<String, List<String>> = emptyMap(), saved: String? = null) {
        if (!observing) {
            navigationHost(this)
            observing = true
        }
        for ((screen, roots) in tabs) navigationDeclareTabs(screen, roots)
        if (saved != null) navigationRestore(saved)
        navigationStart(root)
        state = navigationState()
    }

    /** Whether the entry `key` is showing: the top, or the tab screen whose tab it's in. */
    fun showing(key: String): Boolean {
        val state = state
        return key == state.top || key == state.stack.lastOrNull()
    }

    override fun navigated(state: NavigationState) {
        this.state = state
    }

    fun screenOf(key: String): String = key.substringBefore('#')
}

/** The navigation entry a screen is shown for (its key), given by the host around it. */
val LocalTwinEntry = compositionLocalOf<String?> { null }
