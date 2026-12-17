package dev.nilkons.lazboring;

import android.content.Context;
import android.location.Location;
import android.location.LocationListener;
import android.location.LocationManager;
import android.os.Bundle;
import android.os.Looper;

/** Minimal GPS bridge: forwards location fixes to Rust (see platform/android.rs). */
public class GpsBridge implements LocationListener {
    private LocationManager manager;

    public static native void onFix(double lat, double lon, double accuracy, long timeMs);

    public void start(Context context) {
        manager = (LocationManager) context.getSystemService(Context.LOCATION_SERVICE);
        manager.requestLocationUpdates(LocationManager.GPS_PROVIDER, 1000L, 0f, this, Looper.getMainLooper());
    }

    public void stop() {
        if (manager != null) {
            manager.removeUpdates(this);
            manager = null;
        }
    }

    @Override public void onLocationChanged(Location l) {
        onFix(l.getLatitude(), l.getLongitude(), l.getAccuracy(), l.getTime());
    }
    @Override public void onStatusChanged(String provider, int status, Bundle extras) {}
    @Override public void onProviderEnabled(String provider) {}
    @Override public void onProviderDisabled(String provider) {}
}
