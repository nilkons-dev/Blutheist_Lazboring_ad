package dev.nilkons.lazboring;

import android.Manifest;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.content.pm.ServiceInfo;
import android.os.Build;
import android.os.IBinder;

/** Keeps the process in the foreground while steps are counted. It holds no data. */
public class TrackingService extends Service {
    @Override public int onStartCommand(Intent intent, int flags, int startId) {
        getSystemService(NotificationManager.class).createNotificationChannel(
                new NotificationChannel("tracking", "Step tracking", NotificationManager.IMPORTANCE_LOW));
        PendingIntent open = PendingIntent.getActivity(this, 0,
                getPackageManager().getLaunchIntentForPackage(getPackageName()), PendingIntent.FLAG_IMMUTABLE);
        Notification n = new Notification.Builder(this, "tracking")
                .setSmallIcon(android.R.drawable.ic_menu_directions)
                .setContentTitle("Lazboring")
                .setContentText("Step counting is on")
                .setContentIntent(open)
                .build();
        try {
            if (Build.VERSION.SDK_INT >= 29) {
                int types = Build.VERSION.SDK_INT >= 34 ? ServiceInfo.FOREGROUND_SERVICE_TYPE_HEALTH : 0;
                if (checkSelfPermission(Manifest.permission.ACCESS_FINE_LOCATION) == PackageManager.PERMISSION_GRANTED) {
                    types |= ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION;
                }
                startForeground(1002, n, types);
            } else {
                startForeground(1002, n);
            }
        } catch (RuntimeException e) {
            stopSelf(); // Android refused; counting still works while the app is open.
        }
        return START_NOT_STICKY;
    }

    @Override public IBinder onBind(Intent intent) {
        return null;
    }
}
