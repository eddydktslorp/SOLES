package app.soles.mobile.data

import android.Manifest
import android.app.ActivityManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.app.NotificationCompat
import app.soles.mobile.R

/** Aviso local de cambios pendientes; nunca crea un servicio en segundo plano. */
object SyncNotifier {
    const val CHANNEL_ID = "soles_pending_changes"
    const val NOTIFICATION_ID = 701

    fun isAppVisible(): Boolean {
        val state = ActivityManager.RunningAppProcessInfo()
        ActivityManager.getMyMemoryState(state)
        return state.importance <= ActivityManager.RunningAppProcessInfo.IMPORTANCE_VISIBLE
    }

    fun canNotify(context: Context): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
            context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED

    fun notifyPending(context: Context, count: Int) {
        if (count <= 0 || isAppVisible() || !canNotify(context)) return
        val manager = context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            manager.createNotificationChannel(
                NotificationChannel(CHANNEL_ID, "Cambios pendientes", NotificationManager.IMPORTANCE_DEFAULT).apply {
                    description = "Avisos cuando SOLES espera tu decisión sobre cambios del hub"
                },
            )
        }
        val launch = context.packageManager.getLaunchIntentForPackage(context.packageName)
        val pendingIntent = launch?.let {
            PendingIntent.getActivity(context, 0, it, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        }
        val text = if (count == 1) "1 cambio espera tu decisión en Ajustes." else "$count cambios esperan tu decisión en Ajustes."
        val notification = NotificationCompat.Builder(context, CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_launcher_soles)
            .setContentTitle("SOLES")
            .setContentText(text)
            .setAutoCancel(true)
            .apply { if (pendingIntent != null) setContentIntent(pendingIntent) }
            .build()
        manager.notify(NOTIFICATION_ID, notification)
    }
}
