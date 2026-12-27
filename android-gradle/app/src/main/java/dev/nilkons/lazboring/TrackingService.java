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
import android.graphics.drawable.Icon;
import android.os.Build;
import android.os.IBinder;
import android.os.PowerManager;

/** Keeps the process in the foreground while steps are counted. It holds no data. */
public class TrackingService extends Service {
    /** Implemented in Rust: 0 asks, 1 pauses, 2 resumes; true while paused. */
    private static native boolean control(int command);

    private boolean foreground;
    private boolean paused;
    private PowerManager.WakeLock awake;

    /** Keeps the processor awake with the screen off, only while steps are being counted. */
    private void stayAwake(boolean on) {
        if (awake == null) {
            awake = getSystemService(PowerManager.class)
                    .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "lazboring:steps");
            awake.setReferenceCounted(false);
        }
        if (on) awake.acquire();
        else if (awake.isHeld()) awake.release();
    }

    @Override public void onDestroy() {
        stayAwake(false);
        super.onDestroy();
    }

    private Notification.Action button(String action, String label, int request) {
        PendingIntent press = PendingIntent.getService(this, request,
                new Intent(this, TrackingService.class).setAction(action), PendingIntent.FLAG_IMMUTABLE);
        return new Notification.Action.Builder((Icon) null, label, press).build();
    }

    private Notification build(int command) {
        PendingIntent open = PendingIntent.getActivity(this, 0,
                getPackageManager().getLaunchIntentForPackage(getPackageName()), PendingIntent.FLAG_IMMUTABLE);
        Notification.Builder b = new Notification.Builder(this, "tracking")
                .setSmallIcon(android.R.drawable.ic_menu_directions)
                .setContentTitle("Lazboring")
                .setContentText("Step counting is on")
                .setOnlyAlertOnce(true)
                .setContentIntent(open);
        try {
            paused = control(command);
            if (paused) b.setContentText("Step counting is paused");
            b.addAction(paused ? button("resume", "Resume", 2) : button("pause", "Pause", 1));
        } catch (UnsatisfiedLinkError e) {
            // Rust is not connected: show the notification without a button.
        }
        return b.build();
    }

    @Override public int onStartCommand(Intent intent, int flags, int startId) {
        NotificationManager manager = getSystemService(NotificationManager.class);
        if (intent == null) {
            // Android restarted the service after killing the app: nothing is counting now.
            RecoveryReceiver.remind(this);
            stopSelf(startId);
            return START_NOT_STICKY;
        }
        String action = intent.getAction();
        if (action != null) {
            // Only redraw: calling startForeground again from the background can be refused.
            if (!foreground) {
                stopSelf(startId);
                return START_NOT_STICKY;
            }
            manager.notify(1002, build("pause".equals(action) ? 1 : "resume".equals(action) ? 2 : 0));
            stayAwake(!paused);
            return START_STICKY;
        }
        manager.createNotificationChannel(
                new NotificationChannel("tracking", "Step tracking", NotificationManager.IMPORTANCE_LOW));
        Notification n = build(0);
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
            foreground = true;
            stayAwake(!paused);
            manager.cancel(RecoveryReceiver.ID);
        } catch (RuntimeException e) {
            stopSelf(); // Android refused; counting still works while the app is open.
        }
        return START_STICKY;
    }

    @Override public IBinder onBind(Intent intent) {
        return null;
    }
}
