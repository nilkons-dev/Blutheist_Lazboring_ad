package dev.nilkons.lazboring;

import android.content.ContentValues;
import android.content.Context;
import android.content.pm.PackageManager;
import android.hardware.Sensor;
import android.hardware.SensorEvent;
import android.hardware.SensorEventListener;
import android.hardware.SensorManager;
import android.os.Handler;
import android.net.Uri;
import android.os.Build;
import android.os.HandlerThread;
import android.provider.MediaStore;
import android.provider.Settings;
import java.io.OutputStream;

/** Collects motion sensors off the UI thread and forwards them to Rust. */
public class SensorBridge implements SensorEventListener {
    private SensorManager manager;
    private HandlerThread thread;
    private int boot;

    public static native void onSensor(int kind, long timeNs, float x, float y, float z, int boot);

    /** Returns a bit mask of the sensors that started (same bits as fusion.rs). */
    public int start(Context context, boolean hardwareSteps) {
        stop();
        manager = (SensorManager) context.getSystemService(Context.SENSOR_SERVICE);
        boot = Settings.Global.getInt(context.getContentResolver(), Settings.Global.BOOT_COUNT, 0);
        thread = new HandlerThread("steps");
        thread.start();
        Handler handler = new Handler(thread.getLooper());
        int[] types = {Sensor.TYPE_STEP_DETECTOR, Sensor.TYPE_STEP_COUNTER,
                Sensor.TYPE_ACCELEROMETER, Sensor.TYPE_GYROSCOPE};
        int mask = 0;
        for (int i = 0; i < types.length; i++) {
            if (i < 2 && !hardwareSteps) continue;
            Sensor s = manager.getDefaultSensor(types[i]);
            // Accelerometer 50 Hz; the gyroscope only needs 25 Hz.
            int rate = i < 2 ? SensorManager.SENSOR_DELAY_NORMAL : i == 2 ? 20000 : 40000;
            if (s != null && manager.registerListener(this, s, rate, 0, handler)) mask |= 1 << i;
        }
        return mask;
    }

    public void stop() {
        if (manager != null) manager.unregisterListener(this);
        if (thread != null) thread.quitSafely();
        manager = null;
        thread = null;
    }

    @Override public void onSensorChanged(SensorEvent e) {
        int type = e.sensor.getType();
        int kind = type == Sensor.TYPE_STEP_DETECTOR ? 1 : type == Sensor.TYPE_STEP_COUNTER ? 2
                : type == Sensor.TYPE_ACCELEROMETER ? 4 : 8;
        float y = e.values.length > 1 ? e.values[1] : 0;
        float z = e.values.length > 2 ? e.values[2] : 0;
        onSensor(kind, e.timestamp, e.values[0], y, z, boot);
    }

    private static String sensorLine(SensorManager m, String label, int type) {
        Sensor s = m.getDefaultSensor(type);
        return label + ": " + (s == null ? "NOT AVAILABLE" : s.getName() + " (" + s.getVendor() + ")") + "\n";
    }

    private static String permissionLine(Context c, String name) {
        boolean ok = c.checkSelfPermission("android.permission." + name) == PackageManager.PERMISSION_GRANTED;
        return name + ": " + (ok ? "granted" : "not granted") + "\n";
    }

    /** True when this phone has a hardware step sensor, the only reason to ask for activity access. */
    public boolean hasStepHardware(Context c) {
        SensorManager m = (SensorManager) c.getSystemService(Context.SENSOR_SERVICE);
        return m.getDefaultSensor(Sensor.TYPE_STEP_COUNTER) != null || m.getDefaultSensor(Sensor.TYPE_STEP_DETECTOR) != null;
    }

    /** Device, sensor availability and permissions, as plain text. */
    public String report(Context c) {
        SensorManager m = (SensorManager) c.getSystemService(Context.SENSOR_SERVICE);
        String out = "Device: " + Build.MANUFACTURER + " " + Build.MODEL + "\nAndroid: " + Build.VERSION.RELEASE
                + " (API " + Build.VERSION.SDK_INT + ")\n"
                + sensorLine(m, "Step counter", Sensor.TYPE_STEP_COUNTER)
                + sensorLine(m, "Step detector", Sensor.TYPE_STEP_DETECTOR)
                + sensorLine(m, "Accelerometer", Sensor.TYPE_ACCELEROMETER)
                + sensorLine(m, "Gyroscope", Sensor.TYPE_GYROSCOPE);
        if (Build.VERSION.SDK_INT >= 29) out += permissionLine(c, "ACTIVITY_RECOGNITION");
        if (Build.VERSION.SDK_INT >= 33) out += permissionLine(c, "POST_NOTIFICATIONS");
        android.location.LocationManager l = (android.location.LocationManager) c.getSystemService(Context.LOCATION_SERVICE);
        out += "Phone GPS switch: " + (l.isProviderEnabled(android.location.LocationManager.GPS_PROVIDER) ? "on" : "off") + "\n";
        return out + permissionLine(c, "ACCESS_FINE_LOCATION");
    }

    /** Writes sensor_diagnostics.txt to Downloads. No storage permission; Android 10+ only. */
    public boolean save(Context c, String text) {
        if (Build.VERSION.SDK_INT < 29) return false;
        try {
            ContentValues v = new ContentValues();
            v.put(MediaStore.MediaColumns.DISPLAY_NAME, "sensor_diagnostics.txt");
            v.put(MediaStore.MediaColumns.MIME_TYPE, "text/plain");
            Uri uri = c.getContentResolver().insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, v);
            if (uri == null) return false;
            try (OutputStream o = c.getContentResolver().openOutputStream(uri)) {
                o.write(text.getBytes("UTF-8"));
            }
            return true;
        } catch (Exception e) {
            return false;
        }
    }

    @Override public void onAccuracyChanged(Sensor sensor, int accuracy) {}
}
