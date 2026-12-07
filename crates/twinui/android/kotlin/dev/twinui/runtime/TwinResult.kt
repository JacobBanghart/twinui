package dev.twinui.runtime

import android.app.Activity
import android.app.Application
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.result.ActivityResultLauncher
import androidx.activity.result.contract.ActivityResultContract
import java.util.WeakHashMap

/**
 * An activity result a capability asks for outside composition (a picker, a permission), whose
 * answer survives the activity being recreated while the other app is open: a rotation in the
 * camera app, or the system finishing the activity in the background. Each activity registers it
 * under the same key as it's created, so the registry hands an answer that came back for the old
 * activity to the new one. Create one per contract in the capability's install, before any
 * activity exists. After the OS ended the process, the answer still comes, to the new process:
 * Rust's waiting answer went with the old one, so the capability hands it to the app another way
 * (twinui-photos' `on_pick_after_restart`).
 */
class TwinResult<I, O>(
    application: Application,
    private val key: String,
    private val contract: ActivityResultContract<I, O>,
    /** The answer, with the activity it came back to (to start the next step from). */
    private val onResult: (ComponentActivity, O) -> Unit,
) {
    private val launchers = WeakHashMap<Activity, ActivityResultLauncher<I>>()

    init {
        application.registerActivityLifecycleCallbacks(object : Application.ActivityLifecycleCallbacks {
            override fun onActivityCreated(activity: Activity, state: Bundle?) {
                if (activity is ComponentActivity) {
                    launchers[activity] = activity.activityResultRegistry.register(key, contract) { TwinStart.afterStart { onResult(activity, it) } }
                }
            }

            override fun onActivityStarted(activity: Activity) {}
            override fun onActivityResumed(activity: Activity) {}
            override fun onActivityPaused(activity: Activity) {}
            override fun onActivityStopped(activity: Activity) {}
            override fun onActivitySaveInstanceState(activity: Activity, state: Bundle) {}
            override fun onActivityDestroyed(activity: Activity) {
                launchers.remove(activity)
            }
        })
    }

    /** Asks from [activity] (the one in front by default); false if there's none to ask from. */
    fun launch(input: I, activity: Activity? = TwinRuntime.activity): Boolean {
        val launcher = activity?.let { launchers[it] } ?: return false
        launcher.launch(input)
        return true
    }
}
