package dev.twinui.accessibility

import android.accessibilityservice.AccessibilityButtonController
import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.GestureDescription
import android.app.Application
import android.app.KeyguardManager
import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Intent
import android.graphics.Path
import android.graphics.Rect
import android.os.Build
import android.os.Bundle
import android.os.PowerManager
import android.provider.Settings
import android.util.Log
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityWindowInfo
import dev.twinui.runtime.TwinRuntime
import java.util.concurrent.atomic.AtomicLong
import uniffi.twinui_accessibility.A11yAction
import uniffi.twinui_accessibility.A11yBounds
import uniffi.twinui_accessibility.A11yDeviceState
import uniffi.twinui_accessibility.A11yError
import uniffi.twinui_accessibility.A11yGesture
import uniffi.twinui_accessibility.A11yGlobalAction
import uniffi.twinui_accessibility.A11yNode
import uniffi.twinui_accessibility.A11yRead
import uniffi.twinui_accessibility.A11yTree
import uniffi.twinui_accessibility.A11yWindow
import uniffi.twinui_accessibility.A11yWindowKind
import uniffi.twinui_accessibility.AccessibilityPlatform
import uniffi.twinui_accessibility.accessibilityButtonPressed
import uniffi.twinui_accessibility.accessibilityConnected
import uniffi.twinui_accessibility.accessibilityGestureFinished
import uniffi.twinui_accessibility.installAccessibilityPlatform

private const val TAG = "twinui"

/** twinui-accessibility on Android. The generated application class installs it at startup. */
object TwinAccessibility {
    internal lateinit var app: Application

    /** The bound service; null while the user has it off. */
    @Volatile internal var service: TwinAccessibilityService? = null

    /** Chosen by the app (set_readable: narrowed, or with `dynamic` any); null is every declared package. */
    @Volatile private var chosen: Set<String>? = null

    internal val changes = AtomicLong()

    fun install(application: Application) {
        app = application
        installAccessibilityPlatform(Adapter)
    }

    internal fun declared(): List<String> =
        app.getString(R.string.twinui_accessibility_packages).split(',').map { it.trim() }.filter { it.isNotEmpty() }

    /** twinui.toml's `dynamic`: the app's choice may go past the declared packages. */
    internal fun dynamic(): Boolean = app.resources.getBoolean(R.bool.twinui_accessibility_dynamic)

    private fun readable(): Set<String> = chosen ?: declared().toSet()

    /** Whether the service may copy this app's windows: a readable one, or this app's own. */
    internal fun reads(packageName: CharSequence?): Boolean {
        val name = packageName?.toString() ?: return false
        return name == app.packageName || name in readable()
    }

    /** Events only from what's readable. An empty list would mean every app, so it's never empty. */
    internal fun listenedPackages(): Array<String> = (readable() + app.packageName).toTypedArray()

    /**
     * The last few trees read: their nodes stay live for actions. A node of an older tree answers
     * Gone. Rust reads from any thread, so access is synchronized.
     */
    private class Kept(val packageName: String, val nodes: List<AccessibilityNodeInfo>, val copies: List<A11yNode>)

    private val kept = object : LinkedHashMap<Long, Kept>() {
        override fun removeEldestEntry(eldest: MutableMap.MutableEntry<Long, Kept>?) = size > KEPT_TREES
    }
    private val nextTree = AtomicLong(1)

    private fun keep(tree: Kept): Long {
        val id = nextTree.getAndIncrement()
        synchronized(kept) { kept[id] = tree }
        return id
    }

    private fun kept(tree: Long): Kept? = synchronized(kept) { kept[tree] }

    internal fun forgetTrees() = synchronized(kept) { kept.clear() }

    private object Adapter : AccessibilityPlatform {
        override fun connected(): Boolean = service != null

        override fun openSettings(): Boolean {
            val component = ComponentName(app, TwinAccessibilityService::class.java).flattenToString()
            // The list of services, scrolled to this one where Settings honours the highlight key.
            val page = Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)
                .putExtra(":settings:fragment_args_key", component)
                .putExtra(":settings:show_fragment_args", Bundle().apply { putString(":settings:fragment_args_key", component) })
            return start(page)
        }

        override fun declaredPackages(): List<String> = declared()

        override fun dynamic(): Boolean = TwinAccessibility.dynamic()

        override fun setReadable(packages: List<String>) {
            chosen = packages.toSet()
            service?.applyInfo()
        }

        override fun windows(): List<A11yWindow> {
            val s = service ?: return emptyList()
            return runCatching { s.windows.map(::window) }.getOrElse {
                Log.w(TAG, "twinui-accessibility: windows: $it")
                emptyList()
            }
        }

        override fun tree(windowId: Int): A11yRead {
            val s = service ?: return error(A11yError.NotEnabled)
            return runCatching {
                // Scrolling must not leave the system's node cache serving the previous tree.
                if (Build.VERSION.SDK_INT >= 34) s.clearCache()
                val windows = s.windows
                val window = windows.firstOrNull { it.id == windowId } ?: return error(A11yError.Gone)
                val root = window.root ?: return error(A11yError.Gone)
                val packageName = root.packageName?.toString().orEmpty()
                if (!reads(packageName)) return error(A11yError.NotReadable(packageName))
                val nodes = ArrayList<AccessibilityNodeInfo>()
                val copies = ArrayList<A11yNode>()
                val truncated = copy(root, null, 0, nodes, copies)
                val own = windows.filter { it.root?.packageName?.toString() == app.packageName }.map { bounds(it) }
                val id = keep(Kept(packageName, nodes, copies))
                A11yRead.Tree(A11yTree(id.toULong(), windowId, packageName, copies, own, truncated))
            }.getOrElse { failed(it) }
        }

        override fun refresh(tree: ULong, node: UInt): A11yRead {
            if (service == null) return error(A11yError.NotEnabled)
            val held = kept(tree.toLong()) ?: return error(A11yError.Gone)
            val i = node.toInt()
            val live = held.nodes.getOrNull(i) ?: return error(A11yError.Gone)
            return runCatching {
                if (Build.VERSION.SDK_INT >= 34) service?.clearCache()
                if (!live.refresh()) return error(A11yError.Gone)
                val old = held.copies[i]
                A11yRead.Node(nodeOf(live, old.index, old.parent, old.depth))
            }.getOrElse { failed(it) }
        }

        override fun perform(tree: ULong, node: UInt, action: A11yAction): A11yError? {
            if (service == null) return A11yError.NotEnabled
            val held = kept(tree.toLong()) ?: return A11yError.Gone
            if (!reads(held.packageName)) return A11yError.NotReadable(held.packageName)
            val live = held.nodes.getOrNull(node.toInt()) ?: return A11yError.Gone
            return runCatching {
                val done = when (action) {
                    A11yAction.Click -> live.performAction(AccessibilityNodeInfo.ACTION_CLICK)
                    A11yAction.LongClick -> live.performAction(AccessibilityNodeInfo.ACTION_LONG_CLICK)
                    is A11yAction.SetText -> live.performAction(
                        AccessibilityNodeInfo.ACTION_SET_TEXT,
                        Bundle().apply { putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, action.text) },
                    )
                    A11yAction.ScrollForward -> live.performAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
                    A11yAction.ScrollBackward -> live.performAction(AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD)
                    A11yAction.Focus -> live.performAction(AccessibilityNodeInfo.ACTION_FOCUS)
                }
                if (done) null else A11yError.Refused
            }.getOrElse { A11yError.Failed(it.toString()) }
        }

        override fun gesture(id: ULong, gesture: A11yGesture) {
            val s = service ?: return accessibilityGestureFinished(id, false)
            runCatching { s.perform(id, gesture) }.onFailure {
                Log.w(TAG, "twinui-accessibility: gesture: $it")
                accessibilityGestureFinished(id, false)
            }
        }

        override fun globalAction(action: A11yGlobalAction): Boolean {
            val s = service ?: return false
            return s.performGlobalAction(
                when (action) {
                    A11yGlobalAction.BACK -> AccessibilityService.GLOBAL_ACTION_BACK
                    A11yGlobalAction.HOME -> AccessibilityService.GLOBAL_ACTION_HOME
                    A11yGlobalAction.RECENTS -> AccessibilityService.GLOBAL_ACTION_RECENTS
                    A11yGlobalAction.NOTIFICATIONS -> AccessibilityService.GLOBAL_ACTION_NOTIFICATIONS
                    A11yGlobalAction.QUICK_SETTINGS -> AccessibilityService.GLOBAL_ACTION_QUICK_SETTINGS
                },
            )
        }

        override fun deviceState(): A11yDeviceState = A11yDeviceState(
            screenOn = app.getSystemService(PowerManager::class.java)?.isInteractive ?: true,
            locked = app.getSystemService(KeyguardManager::class.java)?.isKeyguardLocked ?: false,
        )

        override fun changeCount(): ULong = changes.get().toULong()
    }

    private fun error(error: A11yError) = A11yRead.Error(error)

    private fun failed(cause: Throwable): A11yRead {
        Log.w(TAG, "twinui-accessibility: $cause")
        return A11yRead.Error(A11yError.Failed(cause.toString()))
    }

    private fun start(intent: Intent): Boolean {
        val activity = TwinRuntime.activity
        return try {
            if (activity != null) activity.startActivity(intent) else app.startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            true
        } catch (e: ActivityNotFoundException) {
            false
        }
    }

    private fun bounds(window: AccessibilityWindowInfo): A11yBounds {
        val r = Rect().also(window::getBoundsInScreen)
        return A11yBounds(r.left, r.top, r.right, r.bottom)
    }

    private fun window(w: AccessibilityWindowInfo): A11yWindow {
        val packageName = w.root?.packageName?.toString()
        val kind = when (w.type) {
            AccessibilityWindowInfo.TYPE_APPLICATION -> A11yWindowKind.APPLICATION
            AccessibilityWindowInfo.TYPE_INPUT_METHOD -> A11yWindowKind.INPUT_METHOD
            AccessibilityWindowInfo.TYPE_SYSTEM -> A11yWindowKind.SYSTEM
            AccessibilityWindowInfo.TYPE_ACCESSIBILITY_OVERLAY -> A11yWindowKind.ACCESSIBILITY_OVERLAY
            AccessibilityWindowInfo.TYPE_SPLIT_SCREEN_DIVIDER -> A11yWindowKind.SPLIT_SCREEN_DIVIDER
            AccessibilityWindowInfo.TYPE_MAGNIFICATION_OVERLAY -> A11yWindowKind.MAGNIFICATION
            else -> A11yWindowKind.OTHER
        }
        return A11yWindow(
            id = w.id,
            kind = kind,
            layer = w.layer,
            packageName = packageName,
            title = w.title?.toString(),
            bounds = bounds(w),
            focused = w.isFocused,
            active = w.isActive,
            own = packageName == app.packageName,
            readable = reads(packageName),
        )
    }

    /** Depth first, root at 0. True when it stopped at a limit. */
    private fun copy(
        root: AccessibilityNodeInfo,
        parent: UInt?,
        depth: Int,
        nodes: MutableList<AccessibilityNodeInfo>,
        copies: MutableList<A11yNode>,
    ): Boolean {
        if (copies.size >= MAX_NODES) return true
        val index = copies.size.toUInt()
        nodes += root
        copies += nodeOf(root, index, parent, depth.toUInt())
        var truncated = false
        if (depth >= MAX_DEPTH) return root.childCount > 0
        for (i in 0 until root.childCount) {
            val child = root.getChild(i) ?: continue
            truncated = copy(child, index, depth + 1, nodes, copies) || truncated
        }
        return truncated
    }

    private fun nodeOf(n: AccessibilityNodeInfo, index: UInt, parent: UInt?, depth: UInt): A11yNode {
        val r = Rect().also(n::getBoundsInScreen)
        val visible = n.isVisibleToUser
        return A11yNode(
            index = index,
            parent = parent,
            depth = depth,
            // equals() and hashCode() are the window id and source node id: stable across reads.
            source = ((n.windowId.toLong() shl 32) or (n.hashCode().toLong() and 0xffffffffL)).toULong(),
            // A password field's text is never copied.
            text = if (n.isPassword) null else n.text?.toString(),
            hint = if (Build.VERSION.SDK_INT >= 26) n.hintText?.toString() else null,
            description = n.contentDescription?.toString(),
            viewId = n.viewIdResourceName,
            className = n.className?.toString(),
            bounds = A11yBounds(r.left, r.top, r.right, r.bottom),
            clickable = n.isClickable || n.actionList.contains(AccessibilityNodeInfo.AccessibilityAction.ACTION_CLICK),
            longClickable = n.isLongClickable,
            editable = n.isEditable,
            password = n.isPassword,
            scrollable = n.isScrollable,
            enabled = n.isEnabled,
            focused = n.isFocused,
            selected = n.isSelected,
            checked = n.isChecked,
            showingHint = Build.VERSION.SDK_INT >= 26 && n.isShowingHintText,
            visible = visible,
            // Rust adds "covered only by this app's own window" (A11yTree.own_windows).
            shown = visible,
        )
    }

    private const val KEPT_TREES = 4
    private const val MAX_DEPTH = 40
    private const val MAX_NODES = 5000
}

/** The service the user turns on. It only holds the connection; TwinAccessibility does the work. */
class TwinAccessibilityService : AccessibilityService() {
    private val button = object : AccessibilityButtonController.AccessibilityButtonCallback() {
        override fun onClicked(controller: AccessibilityButtonController) = accessibilityButtonPressed()
    }

    override fun onServiceConnected() {
        TwinAccessibility.service = this
        applyInfo()
        if (Build.VERSION.SDK_INT >= 26) accessibilityButtonController.registerAccessibilityButtonCallback(button)
        accessibilityConnected(true)
    }

    /**
     * The packages it listens to. The button's flag stays as the XML has it: Android decides from
     * the running service's flag what a press of the shortcut does, and without it a press turns
     * the service off.
     */
    internal fun applyInfo() {
        val info = serviceInfo ?: return
        info.packageNames = TwinAccessibility.listenedPackages()
        serviceInfo = info
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent) {
        if (TwinAccessibility.reads(event.packageName)) TwinAccessibility.changes.incrementAndGet()
    }

    override fun onInterrupt() = Unit

    override fun onUnbind(intent: Intent?): Boolean {
        disconnect()
        return super.onUnbind(intent)
    }

    override fun onDestroy() {
        disconnect()
        super.onDestroy()
    }

    private fun disconnect() {
        if (TwinAccessibility.service !== this) return
        TwinAccessibility.service = null
        TwinAccessibility.forgetTrees()
        if (Build.VERSION.SDK_INT >= 26) accessibilityButtonController.unregisterAccessibilityButtonCallback(button)
        accessibilityConnected(false)
    }

    /** A tap, or a drag whose finger then holds still (a second stroke continuing the first). */
    internal fun perform(id: ULong, gesture: A11yGesture) {
        fun done(completed: Boolean) = accessibilityGestureFinished(id, completed)
        fun dispatch(description: GestureDescription, then: () -> Unit) {
            val sent = dispatchGesture(description, object : GestureResultCallback() {
                override fun onCompleted(d: GestureDescription) = then()
                override fun onCancelled(d: GestureDescription) = done(false)
            }, null)
            if (!sent) done(false)
        }
        when (gesture) {
            is A11yGesture.Tap -> {
                val path = Path().apply { moveTo(gesture.x, gesture.y) }
                val stroke = GestureDescription.StrokeDescription(path, 0, gesture.durationMs.toLong().coerceAtLeast(1))
                dispatch(GestureDescription.Builder().addStroke(stroke).build()) { done(true) }
            }
            is A11yGesture.Drag -> {
                val path = Path().apply {
                    moveTo(gesture.fromX, gesture.fromY)
                    lineTo(gesture.toX, gesture.toY)
                }
                val holds = gesture.holdMs > 0u
                val move = GestureDescription.StrokeDescription(path, 0, gesture.durationMs.toLong().coerceAtLeast(1), holds)
                dispatch(GestureDescription.Builder().addStroke(move).build()) {
                    if (!holds) return@dispatch done(true)
                    val still = Path().apply { moveTo(gesture.toX, gesture.toY) }
                    val hold = move.continueStroke(still, 0, gesture.holdMs.toLong(), false)
                    dispatch(GestureDescription.Builder().addStroke(hold).build()) { done(true) }
                }
            }
        }
    }
}
