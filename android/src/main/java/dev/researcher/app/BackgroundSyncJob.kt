package dev.researcher.app

import android.app.ActivityManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.BitmapFactory
import android.os.Build
import android.util.Log
import dev.rune.RuneActivity
import dev.rune.RuneCredentials
import org.json.JSONObject
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.nio.ByteBuffer
import java.util.Base64
import java.util.concurrent.atomic.AtomicLong

class BackgroundSyncJob : JobService() {
    override fun onStartJob(params: JobParameters): Boolean {
        Log.d(TAG, "start")
        Thread {
            try {
                runCheck(applicationContext)
            } catch (t: Throwable) {
                Log.w(TAG, "Background check failed: ${t.javaClass.simpleName}")
            } finally {
                jobFinished(params, false)
            }
        }.start()
        return true
    }

    override fun onStopJob(params: JobParameters): Boolean = false

    companion object {
        private const val TAG = "H1Background"
        private const val JOB_ID = 9001
        private const val PREFS = "h1_background_sync"
        private const val KEY_SEEDED = "seeded"
        private const val KEY_SEEN = "seen"
        private const val SERVICE_TOKEN = "dev.researcher.app.token"
        private const val AAD_DOMAIN = "rune:credentials:android:aad:v1\u0000"
        private const val CHANNEL_SILENT = "rune.notifications.silent"
        private const val GROUP = "researcher-notifications"
        private const val EXTRA_ID = "dev.rune.notify.NOTIFICATION_ID"
        private const val EXTRA_PAYLOAD = "dev.rune.notify.NOTIFICATION_PAYLOAD"
        private const val EXTRA_NONCE = "dev.rune.notify.NOTIFICATION_NONCE"
        private const val API_URL = "https://api.hackerone.com/v1/hackers/me/notifications?page%5Bsize%5D=25"
        private val NONCE = AtomicLong(System.currentTimeMillis())

        fun ensureScheduled(context: Context) {
            try {
                val js = context.getSystemService(Context.JOB_SCHEDULER_SERVICE) as? JobScheduler ?: return
                val same = js.allPendingJobs.count { it.id == JOB_ID }
                if (same == 1) return
                if (same > 1) js.cancel(JOB_ID)
                val job = JobInfo.Builder(JOB_ID, ComponentName(context, BackgroundSyncJob::class.java))
                    .setPersisted(true)
                    .setPeriodic(15 * 60 * 1000L, 5 * 60 * 1000L)
                    .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
                    .build()
                js.schedule(job)
            } catch (t: Throwable) {
                Log.w(TAG, "Schedule failed: ${t.javaClass.simpleName}")
            }
        }

        private fun runCheck(context: Context) {
            if (!notificationsEnabled(context)) {
                Log.d(TAG, "disabled")
                return
            }
            if (!canPost(context)) {
                Log.d(TAG, "cannot post")
                return
            }
            val session = readToken(context)
            if (session == null) {
                Log.d(TAG, "no token")
                return
            }
            val items = fetchNotifications(session.first, session.second)
            if (items == null) {
                Log.d(TAG, "fetch failed")
                return
            }
            val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            val seeded = prefs.getBoolean(KEY_SEEDED, false)
            val seen = prefs.getStringSet(KEY_SEEN, emptySet())?.toMutableSet() ?: mutableSetOf()
            val foreground = isForeground(context)
            var posted = 0
            if (seeded && !foreground) {
                for (item in items) {
                    if (item.unread && item.id.isNotEmpty() && item.id !in seen && posted < 5) {
                        if (postNotification(context, item)) posted++
                    }
                }
            }
            val nextSeen = LinkedHashSet<String>()
            for (item in items) {
                if (item.id.isNotEmpty()) nextSeen.add(item.id)
            }
            var kept = 0
            for (id in seen) {
                if (nextSeen.add(id)) {
                    kept++
                    if (kept >= 200) break
                }
            }
            prefs.edit().putBoolean(KEY_SEEDED, true).putStringSet(KEY_SEEN, nextSeen).apply()
            Log.d(TAG, "checked=${items.size} posted=$posted seeded=$seeded foreground=$foreground")
        }

        private fun notificationsEnabled(context: Context): Boolean {
            return try {
                val file = File(context.filesDir, "config/dev.researcher.app/prefs.json")
                if (!file.isFile) return true
                val root = JSONObject(file.readText(Charsets.UTF_8))
                val raw = root.optString("settings", "")
                if (raw.isEmpty()) return true
                JSONObject(raw).optBoolean("notifications_enabled", true)
            } catch (_: Throwable) {
                true
            }
        }

        private fun canPost(context: Context): Boolean {
            if (Build.VERSION.SDK_INT >= 33) {
                if (context.checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
                    return false
                }
            }
            val nm = context.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return false
            return nm.areNotificationsEnabled()
        }

        private fun readToken(context: Context): Pair<String, String>? {
            return try {
                val creds = RuneCredentials.getOrCreate(context)
                val service = SERVICE_TOKEN
                val prefix = "v1:" + b64url(service.toByteArray(Charsets.UTF_8)) + ":"
                val listed = creds.list(prefix)
                if (listed.getOrNull(0) != "ok") return null
                val keys = listed.getOrNull(1) as? Array<*> ?: return null
                val key = keys.firstOrNull() as? String ?: return null
                val parts = key.split(':')
                if (parts.size != 3) return null
                val account = String(Base64.getUrlDecoder().decode(parts[2]), Charsets.UTF_8)
                val result = creds.get(key, buildAad(service, account))
                if (result.getOrNull(0) != "ok") return null
                val secret = result.getOrNull(1) as? ByteArray ?: return null
                val token = String(secret, Charsets.UTF_8).trim()
                if (token.isEmpty()) return null
                Pair(account, token)
            } catch (t: Throwable) {
                Log.w(TAG, "Credential read failed: ${t.javaClass.simpleName}")
                null
            }
        }

        private fun b64url(bytes: ByteArray): String =
            Base64.getUrlEncoder().withoutPadding().encodeToString(bytes)

        private fun buildAad(service: String, account: String): ByteArray {
            val domain = AAD_DOMAIN.toByteArray(Charsets.UTF_8)
            val svc = service.toByteArray(Charsets.UTF_8)
            val acct = account.toByteArray(Charsets.UTF_8)
            val buf = ByteBuffer.allocate(domain.size + 8 + svc.size + acct.size)
            buf.put(domain)
            buf.putInt(svc.size)
            buf.put(svc)
            buf.putInt(acct.size)
            buf.put(acct)
            return buf.array()
        }

        private fun fetchNotifications(username: String, token: String): List<Notif>? {
            var conn: HttpURLConnection? = null
            return try {
                conn = (URL(API_URL).openConnection() as HttpURLConnection).apply {
                    requestMethod = "GET"
                    connectTimeout = 15000
                    readTimeout = 15000
                    setRequestProperty("Accept", "application/json")
                    setRequestProperty("Accept-Encoding", "identity")
                    setRequestProperty("User-Agent", "HackerOne/0.1 (independent unofficial client)")
                    val auth = Base64.getEncoder().encodeToString("$username:$token".toByteArray(Charsets.UTF_8))
                    setRequestProperty("Authorization", "Basic $auth")
                }
                val code = conn.responseCode
                if (code !in 200..299) {
                    Log.w(TAG, "API HTTP $code")
                    return null
                }
                val body = conn.inputStream.bufferedReader(Charsets.UTF_8).use { it.readText() }
                val data = JSONObject(body).optJSONArray("data") ?: return emptyList()
                val out = ArrayList<Notif>(data.length())
                for (i in 0 until data.length()) {
                    val v = data.optJSONObject(i) ?: continue
                    val attrs = v.optJSONObject("attributes") ?: JSONObject()
                    val rawId = v.opt("id")
                    val id = if (rawId is String) rawId else if (rawId is Number) rawId.toString() else ""
                    out.add(
                        Notif(
                            id = id,
                            unread = attrs.optBoolean("unread", false),
                            actor = str(attrs, "actor_name"),
                            message = str(attrs, "message"),
                            url = str(attrs, "url"),
                            reportId = str(attrs, "report_id"),
                            reportTitle = str(attrs, "report_title"),
                            programName = str(attrs, "program_name"),
                            contentTier = str(attrs, "content_tier") ?: "minimal",
                        )
                    )
                }
                out
            } catch (t: Throwable) {
                Log.w(TAG, "API fetch failed: ${t.javaClass.simpleName}")
                null
            } finally {
                conn?.disconnect()
            }
        }

        private fun str(obj: JSONObject, key: String): String? {
            if (!obj.has(key) || obj.isNull(key)) return null
            val v = obj.opt(key)
            return if (v is String) v else if (v is Number || v is Boolean) v.toString() else null
        }

        private fun isForeground(context: Context): Boolean {
            return try {
                val am = context.getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager ?: return false
                val pkg = context.packageName
                am.runningAppProcesses?.any {
                    it.processName == pkg && it.importance <= ActivityManager.RunningAppProcessInfo.IMPORTANCE_FOREGROUND
                } == true
            } catch (_: Throwable) {
                false
            }
        }

        private fun postNotification(context: Context, n: Notif): Boolean {
            return try {
                val nm = context.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return false
                ensureChannel(nm)
                val notifId = "researcher-${n.id}"
                val payload = encodePayload(notifId, listOf("route" to n.route()))
                val intent = Intent(context, RuneActivity::class.java).apply {
                    addFlags(
                        Intent.FLAG_ACTIVITY_SINGLE_TOP or
                            Intent.FLAG_ACTIVITY_CLEAR_TOP or
                            Intent.FLAG_ACTIVITY_NEW_TASK
                    )
                    if (Build.VERSION.SDK_INT >= 29) identifier = notifId
                    putExtra(EXTRA_ID, notifId)
                    putExtra(EXTRA_PAYLOAD, payload)
                    putExtra(EXTRA_NONCE, NONCE.getAndIncrement().toString())
                }
                val pi = PendingIntent.getActivity(
                    context,
                    requestCodeForId(notifId),
                    intent,
                    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
                )
                val builder = Notification.Builder(context, CHANNEL_SILENT)
                    .setContentTitle(n.title())
                    .setContentText(n.body())
                    .setSmallIcon(R.drawable.ic_notification)
                    .setAutoCancel(true)
                    .setGroup(GROUP)
                    .setContentIntent(pi)
                BitmapFactory.decodeResource(context.resources, R.drawable.notification_mark)
                    ?.let { builder.setLargeIcon(it) }
                nm.notify(notifId, 0, builder.build())
                true
            } catch (t: Throwable) {
                Log.w(TAG, "Post failed: ${t.javaClass.simpleName}")
                false
            }
        }

        private fun ensureChannel(nm: NotificationManager) {
            if (Build.VERSION.SDK_INT >= 26) {
                val channel = NotificationChannel(
                    CHANNEL_SILENT,
                    "HackerOne (Silent)",
                    NotificationManager.IMPORTANCE_LOW,
                )
                channel.description = "Silent notifications"
                channel.enableVibration(false)
                channel.setSound(null, null)
                channel.setShowBadge(true)
                nm.createNotificationChannel(channel)
            }
        }

        private fun encodePayload(id: String, info: List<Pair<String, String>>): String {
            val sb = StringBuilder("rn1:")
            fun put(value: String) {
                sb.append(value.toByteArray(Charsets.UTF_8).size).append(':').append(value)
            }
            put(id)
            sb.append(info.size).append(':')
            for ((k, v) in info) {
                put(k)
                put(v)
            }
            return sb.toString()
        }

        private fun requestCodeForId(id: String): Int {
            var hash = 0x811c9dc5.toInt()
            for (b in id.toByteArray(Charsets.UTF_8)) {
                hash = hash xor (b.toInt() and 0xff)
                hash *= 0x01000193
            }
            return hash and 0x7fffffff
        }

        private fun firstNonBlank(vararg values: String?): String {
            for (v in values) {
                if (!v.isNullOrBlank()) return v.trim()
            }
            return ""
        }

        private data class Notif(
            val id: String,
            val unread: Boolean,
            val actor: String?,
            val message: String?,
            val url: String?,
            val reportId: String?,
            val reportTitle: String?,
            val programName: String?,
            val contentTier: String,
        ) {
            fun title(): String {
                if (contentTier.equals("none", ignoreCase = true)) return "New HackerOne notification"
                return firstNonBlank(programName, actor, "HackerOne")
            }

            fun body(): String {
                if (contentTier.equals("none", ignoreCase = true)) return "Open HackerOne to view this update."
                return firstNonBlank(message, reportTitle, "You have a new notification.")
            }

            fun route(): String {
                val rid = reportId?.trim().orEmpty()
                if (rid.isNotEmpty()) return "report/$rid"
                val raw = url?.trim().orEmpty()
                if (raw.isNotEmpty()) {
                    val path = raw
                        .removePrefix("https://hackerone.com/")
                        .removePrefix("http://hackerone.com/")
                        .trimStart('/')
                    if (path.startsWith("reports/")) {
                        val id = path.removePrefix("reports/").split('/', '?', '#').firstOrNull().orEmpty()
                        if (id.isNotEmpty()) return "report/$id"
                    }
                    if (path.startsWith("programs/")) {
                        val handle = path.removePrefix("programs/").split('/', '?', '#').firstOrNull().orEmpty()
                        if (handle.isNotEmpty()) return "program/$handle"
                    }
                }
                return "notifications"
            }
        }
    }
}
