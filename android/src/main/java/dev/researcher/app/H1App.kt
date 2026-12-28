package dev.researcher.app

import android.app.Activity
import android.app.Application
import android.os.Bundle
import java.io.File

class H1App : Application() {
    override fun onCreate() {
        super.onCreate()
        try {
            File(filesDir, "notification_icon_id").writeText(R.drawable.ic_notification.toString())
        } catch (_: Throwable) {
        }
        registerActivityLifecycleCallbacks(object : ActivityLifecycleCallbacks {
            override fun onActivityStarted(activity: Activity) {
                BackgroundSyncJob.ensureScheduled(this@H1App)
            }

            override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) {}
            override fun onActivityResumed(activity: Activity) {}
            override fun onActivityPaused(activity: Activity) {}
            override fun onActivityStopped(activity: Activity) {}
            override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) {}
            override fun onActivityDestroyed(activity: Activity) {}
        })
    }
}
