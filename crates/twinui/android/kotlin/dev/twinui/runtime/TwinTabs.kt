package dev.twinui.runtime

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Badge
import androidx.compose.material3.BadgedBox
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import uniffi.twinui.navigationDeclareTabs
import uniffi.twinui.navigationSelectTab

/** One tab of a screen whose view is `Tabs`: the screen at the root of its stack, and its item in the bar. */
class TwinTab(val screen: String, val title: String, val icon: ImageVector, val badge: String?)

/**
 * A tab screen: Material's NavigationBar under the chosen tab's stack, each tab a stack of its
 * own in Rust (twinui::navigation). A tap on another tab shows its stack as it was left; a tap
 * on the chosen one pops it to its root. Back (TwinNavHost's) leaves a tab's stack, then goes to
 * the first tab, then leaves. The tab switched away from is covered, as a push covers a screen:
 * its top exits, and enters again when it's chosen.
 *
 * Only the chosen tab is composed; each screen's saveable state (a scroll position) is kept by
 * its entry while it's in a stack.
 */
@Composable
fun TwinTabs(route: String, tabs: List<TwinTab>, modifier: Modifier = Modifier, screen: @Composable (key: String, modifier: Modifier) -> Unit) {
    val key = LocalTwinEntry.current ?: route
    val bar = TwinNavigation.state.tabs.firstOrNull { it.key == key }
    if (bar == null) {
        // Reached by name before Rust knew its tabs: they come with the next state.
        LaunchedEffect(route) { navigationDeclareTabs(route, tabs.map { it.screen }) }
        return
    }
    val holder = rememberSaveableStateHolder()
    val selected = bar.selected.toInt()
    Scaffold(
        modifier = modifier,
        // The host pads the top; the bar clears the navigation bar.
        contentWindowInsets = WindowInsets(0),
        bottomBar = {
            NavigationBar {
                tabs.forEachIndexed { index, tab ->
                    val badge = tab.badge.takeIf(::shown)
                    NavigationBarItem(
                        selected = index == selected,
                        onClick = { navigationSelectTab(key, index.toUInt()) },
                        icon = {
                            BadgedBox(badge = { if (badge != null) Badge { Text(badge) } }) {
                                Icon(tab.icon, contentDescription = null)
                            }
                        },
                        label = { Text(tab.title) },
                        // The item hides its icon's semantics, the badge's with them: TalkBack
                        // reads the count with the title ("Inbox, 3"), as iOS reads its badge.
                        modifier = Modifier.testTag("tab-${tab.screen}").semantics {
                            if (badge != null) contentDescription = "${tab.title}, $badge"
                        },
                    )
                }
            }
        },
    ) { padding ->
        val top = bar.stacks.getOrNull(selected)?.lastOrNull() ?: return@Scaffold
        Box(Modifier.padding(padding).consumeWindowInsets(padding)) {
            AnimatedContent(targetState = top, transitionSpec = { fadeIn() togetherWith fadeOut() }, label = "twinui tab") { entry ->
                holder.SaveableStateProvider(entry) {
                    CompositionLocalProvider(LocalTwinEntry provides entry) { screen(entry, Modifier) }
                }
            }
        }
    }
}

/** A badge shows unless it's empty or a count of none. */
private fun shown(badge: String?): Boolean = !badge.isNullOrEmpty() && badge != "0"
