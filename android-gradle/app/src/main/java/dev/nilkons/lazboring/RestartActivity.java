package dev.nilkons.lazboring;

import android.app.Activity;
import android.content.Intent;
import android.os.Bundle;
import android.os.Process;

/**
 * Runs in its own process. A second window cannot be drawn in the process that kept counting after
 * the first one was closed, so this ends that process and opens the app again.
 */
public class RestartActivity extends Activity {
    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        int old = getIntent().getIntExtra("pid", 0);
        if (old > 0) Process.killProcess(old);
        Intent app = getPackageManager().getLaunchIntentForPackage(getPackageName());
        if (app != null) {
            startActivity(app.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TASK));
        }
        finish();
        // So that the next restart starts clean.
        Process.killProcess(Process.myPid());
    }
}
