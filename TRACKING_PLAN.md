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
