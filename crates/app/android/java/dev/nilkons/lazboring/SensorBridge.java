package dev.nilkons.lazboring;

import android.content.Context;
import android.hardware.Sensor;
import android.hardware.SensorEvent;
import android.hardware.SensorEventListener;
import android.hardware.SensorManager;
import android.os.Handler;
import android.os.HandlerThread;
import android.provider.Settings;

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

    @Override public void onAccuracyChanged(Sensor sensor, int accuracy) {}
}
