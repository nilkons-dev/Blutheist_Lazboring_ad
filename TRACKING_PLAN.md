# Tracking plan
| Stage | Status | Remaining |
|---|---|---|
| 1 Step detection finalization | Code written, simulated tests only. NOT verified | CI APK build, phone tests, threshold tuning from recorded data, vertical/diagonal shake with rotation |
| 2 Vehicle detection | Code written, simulated only | Road tests, tuning, slow traffic, event history, notification buttons (needs Stage 3) |
| 3A Keep-alive foreground service | Code written; Android target type-check and javac pass; APK not built | CI build, screen-off phone test |
| 3A location fix | COARSE + FINE requested together; ride adds location type to the service | CI build, grant location on Android 12+, screen-off ride |
| 3B Background state, notification actions, recovery | Not started | See brief |
| 4 GPS route tracking | Not started (only bike distance exists) | Filtering, route storage, local polyline, history |
| 5 Integration and optimization | Not started | Diagnostics, sensor sampling, battery measurement |
| 6 Final testing and release | Not started | Device matrix, field tests, versionCode, release notes |

Vehicle detection is only fully useful after Stage 3, because sensors pause in the background.

## Step fix after the first phone test (2026-12-22)
Phone result: one hour of walking/running/riding showed 0 steps. Cause NOT confirmed (no sensor data).
Change: the hardware step counter is now the first source (supersedes the old order "detector, accelerometer,
counter"). Its live readings are added in full and are not motion-gated, so hard shaking may count.
Detector/accelerometer stand in if 40 of their steps pass with no counter movement; `ahead` prevents double
counting. Home shows a live sensor line while counting (source and event counts).
Verified: 121 core tests, desktop `cargo check` of the app. Not verified: Android build, device accuracy.
Next: get a screenshot of the sensor line after a 100-step walk before Stage 3B.
Latest source: `Lazboring-Stage3A-stepfix.zip`.

## Adaptive detection and diagnostics (2026-12-23)
Zero-step report: root cause NOT confirmed (no device data). Reproduced in simulation and fixed:
gentle walking gave 0 (motion filter too strict); counter and detector both silent gave 0 (gap in the
previous step fix). Also likely: the first tap only asked for permission; counting now starts on grant.
Added: per-phone still-gravity calibration (learned each session, not saved), no activity prompt on phones
without step sensors, Profile > Sensor diagnostics with refresh, Downloads export (Android 10+) and share.
Verified: 125 core tests (simulated), desktop cargo check, android.rs type-check with a stubbed
slint::android, javac against android-34. Not verified: APK build, anything on a phone, accuracy.
Not done: saved calibration, Stage 3B. Latest source: `Lazboring-Stage3A-adaptive.zip`.
Next: get sensor_diagnostics.txt after a counted 100-step walk and tune from it.

## Shake rejection and GPS walk check (2026-12-23)
Phone result: counting works, but hand shaking also counted.
Added: counter readings are dropped when the last few seconds look like clear shaking; optional "GPS walk check"
(Home, off by default): with a fresh accurate fix, steps are held until 12 m+ of movement and dropped after 45 s,
with a pace label. Indoors / poor GPS passes steps through, so indoor shaking that looks like walking can still
count. Backlog after a stalled timer (screen off) is not judged. Held steps are lost if the app is closed.
Verified: 129 simulated core tests, desktop cargo check. Not verified: APK build, phone behaviour.
Latest source: `Lazboring-Stage3A-walkcheck.zip`. Then Stage 3B.
