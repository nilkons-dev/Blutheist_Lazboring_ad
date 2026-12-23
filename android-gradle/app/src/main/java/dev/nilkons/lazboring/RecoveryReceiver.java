package dev.nilkons.lazboring;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import org.json.JSONObject;

/**
 * Counting cannot restart without the activity (the Rust code lives there), so after a
 * reboot, an app update or a system kill this only asks the user to open the app.
 */
public class RecoveryReceiver extends BroadcastReceiver {
    static final int ID = 1003;

    @Override public void onReceive(Context context, Intent intent) {
        String action = intent.getAction();
        if (Intent.ACTION_BOOT_COMPLETED.equals(action) || Intent.ACTION_MY_PACKAGE_REPLACED.equals(action)) {
            remind(context);
        }
    }

    /** True when the save file says counting was on and not paused. */
    private static boolean wasCounting(Context context) {
        File file = new File(context.getNoBackupFilesDir(), "state.json");
        if (!file.exists()) file = new File(context.getFilesDir(), "state.json");
        try {
            String text = new String(Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8);
            JSONObject saved = new JSONObject(text).optJSONObject("step_checkpoint");
            return saved != null && !saved.optBoolean("paused");
        } catch (Exception e) {
            return false;
        }
    }

    static void remind(Context context) {
        if (!wasCounting(context)) return;
        NotificationManager manager = context.getSystemService(NotificationManager.class);
        manager.createNotificationChannel(new NotificationChannel(
                "recovery", "Counting stopped", NotificationManager.IMPORTANCE_DEFAULT));
        PendingIntent open = PendingIntent.getActivity(context, 0,
                context.getPackageManager().getLaunchIntentForPackage(context.getPackageName()),
                PendingIntent.FLAG_IMMUTABLE);
        manager.notify(ID, new Notification.Builder(context, "recovery")
                .setSmallIcon(android.R.drawable.ic_menu_directions)
                .setContentTitle("Lazboring")
                .setContentText("Step counting stopped. Tap to continue.")
                .setContentIntent(open)
                .setAutoCancel(true)
                .build());
    }
}
