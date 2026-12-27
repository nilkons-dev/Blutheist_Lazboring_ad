# Tracking plan
| Stage | Status | Remaining |
|---|---|---|
| 1 Step detection finalization | Code written, simulated tests only. NOT verified | CI APK build, phone tests, threshold tuning from recorded data, vertical/diagonal shake with rotation |
| 2 Vehicle detection | Code written, simulated only | Road tests, tuning, slow traffic, event history, notification buttons (needs Stage 3) |
| 3A Keep-alive foreground service | Code written; Android target type-check and javac pass; APK not built | CI build, screen-off phone test |
| 3A location fix | COARSE + FINE requested together; ride adds location type to the service | CI build, grant location on Android 12+, screen-off ride |
| 3B Background state, notification actions, recovery | Items a, b, c written, not run on a phone | Phone check of a, b, c; item d needs measured gaps |
| 4 GPS route tracking | 4A and 4B written, not run on a phone | Real walk + vehicle journey |
| 5 Integration and optimization | Not started | Diagnostics, sensor sampling, battery measurement |
| 6 Final testing and release | Not started | Device matrix, field tests, versionCode, release notes |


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

## Latest: location asked with the other permissions (2026-12-23)
Phone results for the previous build: hand shaking no longer counts; 93 of 100 walked steps with GPS on.
Change: the GPS walk check button is gone. The first "Start counting steps" asks activity, location and
notifications together; with precise location the GPS check runs automatically while counting (more battery).
Not verified: APK build and phone behaviour of this change. Stage 3B not started.
Latest source: `Lazboring-Stage3A-autogps.zip`. Next: check battery and the 93/100 gap (export diagnostics),
then Stage 3B item a.

## Step over-count fix + Stage 3B item a (2026-12-23)
Phone report: 2-6 extra steps per walk, sometimes 10-12+ too many or too few. Device cause NOT confirmed.
Reproduced in simulation and fixed (both over-counts):
- silent step detector: accelerometer steps were added on top of the leading counter (108 walked, 129 counted);
- lagging counter: the unmatched part of stand-in steps was forgotten and counted again (60 walked, 90 counted).
Also fixed: vehicle detection saw each live step twice.
3B item a: `journal.rs` (sensor thread writes uncollected steps every 5 s; applied once after a restart) and
vehicle detection updated on the sensor thread; the timer only shows the message. versionCode 16842754.
Diagnostics now shows: counter rise, dropped as shaking, added by other sensors, dropped by GPS check, longest timer gap.
Verified: 134 core tests (simulated), desktop `cargo check`. Not run: Android target check, javac (android.rs
and Java unchanged), APK build, phone.
Possible under-count left by design: with a good GPS fix, walking within about 12 m drops steps after 45 s.

## Stage 3B item b: notification Pause/Resume (2026-12-23)
The tracking notification has one button (Pause or Resume). It calls Rust directly (`TrackingService.control`),
so it works while the screen timer is stopped. Pause is saved (`Checkpoint.paused`), survives restart and
midnight; steps taken while paused are never counted. The in-app step button resumes a paused count.
A redraw uses `notify`, not `startForeground`. versionCode 16842755.
Verified: 135 core tests (simulated), desktop and aarch64-linux-android `cargo check` (C compiler and d8 were
stand-ins; nothing linked or dexed, GPS bridge not built), javac of all Java against android-34.
Not verified: APK build, the buttons on a phone. Events the phone delays until after Resume may be counted.

## Stage 3B item c: restart and reboot recovery (2026-12-23)
Fixed (reproduced in a test): after a reboot, recovery was capped by the difference of the two uptimes (2000 steps
became 35) and subtracted stand-in steps of the old boot.
Added: `RecoveryReceiver` reminds "Step counting stopped. Tap to continue." after reboot or app update, and the
sticky service does the same when Android restarts it after a kill, only if counting was on and not paused.
Counting itself cannot restart without opening the app (Rust lives in the activity); opening it resumes and
recovers same-day steps from the hardware counter. One service instance, no duplicates. Force stop blocks all
of this. versionCode 16842756.
Verified: 137 core tests (simulated), javac, manifest parses. Not verified: APK build, anything on a phone.

## App freeze fix (2026-12-23)
Phone report: "Lazboring isn't responding" after allowing permissions and starting counting.
Cause (reproduced on desktop): `diagnostics_text` locked the GPS walk mutex twice in one `format!`, so the screen
thread waited on itself. It runs by itself 5 timer ticks after launch. Fixed; the Java sensor report is also read
before taking the fusion lock. The screen now redraws as soon as counting starts. versionCode 16842757.
Verified: `cargo test -p lazboring --test freeze` (new; froze before the fix, passes after; not part of CI),
137 core tests, desktop `cargo check`. Not verified: APK build of this change, phone. Java and `android.rs` unchanged.
Lesson: `cargo check` cannot find this; run the freeze test after any controller change.

## First phone result of Stage 3B + diagnostics (2026-12-23)
Phone (OPPO CPH2669, Android 14): no freeze. 100 counted steps, Home showed 95; diagnostics about 30 s later:
session 105, counter rise 105, nothing dropped by shake, motion or GPS filters, longest timer gap 1 s.
Home value at report time was not recorded, so the cause of 95 is NOT known. Candidates: first counter reading is
only a baseline, late counter batches, GPS hold. Sensors are all non-wakeup; the gyroscope is a virtual
"pseudo-gyro" (weaker shake evidence). No counting change.
Added: diagnostics lines "Steps shown on Home today" and "waiting" (GPS hold). Fixed a missing-glyph box beside
the step goal. versionCode 16842758. Verified: 137 core tests, freeze test, desktop check. Not verified: APK, phone.

## Stage 4A: ride route recording and storage (2026-12-23)
Bike rides record a route (`crates/core/src/route.rs`), one file per ride in `routes/` beside state.json, written
every 10 s from the GPS callback and on stop; same filter as ride distance; jumps and signal holes break the line;
under 20 m is not kept. Turning step counting off during a ride keeps the service. Diagnostics shows saved routes
(no coordinates). versionCode 16842759. No walk routes, no drawing (4B). Coordinates are not exported.
Known: background recording needs step counting on; if counting is turned off mid-ride the notification still says
"Step counting is on".
Verified: 141 core tests (simulated), freeze test now also records and saves a simulated ride, desktop check.
Not verified: APK build, a real ride, screen-off GPS. 3B-a, b, c phone checks are still not done.

## Stage 4B: day route with walking (green) and vehicle (red) (2026-12-23)
User's decision: no bike-specific feature. The button is "Start/Stop vehicle ride" (manual override), "Bike km" is
"Vehicle km" (saved field is still `bike`). The route records by itself while counting is on (also during a manual
ride), one file per day `routes/<date>.json`; not while counting is paused by the user. Auto vehicle detection
colours red and repaints up to 120 s back when the decision arrives. Home has a Route card: older/newer day, delete.
`route.rs` replaces `RideTracker`; one GPS sink feeds vehicle detection, walk check and route. versionCode 16842760.
Known: slower than about 22 km/h is not auto-detected (stays green); indoor GPS drift can draw small squiggles;
distance in vehicle is GPS-based; no map background; notification text unchanged during a manual ride.
Verified: 140 core tests (simulated), freeze test with a simulated ride and delete, desktop check, card rendered on
desktop. Not verified: APK build, any real journey, phone rendering. 3B-a, b, c phone checks still open.

## Phone walk on Stage 4B + GPS and step diagnostics (2026-12-23)
Phone: 100 counted steps, Home 103. No route line. Diagnostics: GPS walk check on, "no fresh GPS", 0 route points,
0 saved days, so no fix of 25 m or better reached the route. Whether any fix arrived is NOT known.
Same report: session and counter rise 114, Home 103, nothing dropped or waiting in the GPS check. The gap of 11 is
NOT explained by the code read so far (last time 105 vs 95).
Added (no counting or route rule changed): diagnostics lines "Phone GPS switch", "GPS fixes received", "added since
start", "Taken by the app / not yet taken / largest single counter jump"; GPS status line on the Route card.
versionCode 16842761. Verified: 141 core tests (simulated), freeze test, javac, aarch64 Android `cargo check`
(stand-in C compiler and d8). Not verified: APK build, phone, how the status line looks.
Next: outdoors, wait for "GPS: ready", walk 200 m with one turn, send diagnostics and a Home screenshot.

## Phone report on diagnostics build + Location-off notice (2026-12-23)
User: a counted 100-step walk was counted correctly. Diagnostics: all four sensors registered and delivering,
no fallback, counter rise 147 = taken 144 + pending 3, largest counter jump 15. "Phone GPS switch: off" and
0 GPS fixes: that is why no route was drawn in this run. Route, vehicle detection and GPS walk check are untested.
The older 114 vs 103 gap did not show this time; its cause was never confirmed.
Added: Route card and start toast say when Location is off, with a "Turn on Location" button. versionCode 16842762.
Verified: freeze test, aarch64 Android `cargo check` (stand-in C compiler and d8). Not verified: APK, phone.
Next: Location on, outdoor 200 m with a turn (4A/4B); then 3B-a (screen off, notification Pause/Resume) and 3B-b (reboot).

## Phone result: route works on the phone; clearer distance labels (2026-12-23)
Real device (OPPO CPH2669): 1,423 steps on Home; route drawn, 0.88 km GPS against 1.00 km from steps (x 0.71 m);
1,152 usable fixes, best +-4 m, 0 gaps, longest timer gap 1 s. Report adds up: rise 1458 + 20 recovered = 1478
(the 20 is inferred from the code) = taken 1466 + pending 12; 1466 - 43 dropped by GPS check = 1423.
Not known: whether the 43 dropped steps were real. Vehicle route untested (no ride yet).
Changed: "Walk (from steps)" and "Walking (GPS)" labels, status line wording, diagnostics "Recovered after a
restart". versionCode 16842763. Verified: 141 core tests, freeze test. Not verified: APK, phone.
Next: user's Pause/Resume and reboot checks (3B), a real vehicle ride (4B), whether the 43 drops were real walking.

## Event log for field tests (2026-12-23)
`core/src/events.rs` + `State.events` (last 150 lines, saved): counting on/off, notification Pause/Resume,
vehicle pause/end, Location off/on, recovered steps, GPS-check drops, screen-timer gaps of 60 s or more. Each line
has the time and the steps counted so far. The newest 60 are in Sensor diagnostics. Lines from other threads are
saved at the next timer tick, so they are lost if the process dies before it. versionCode 16842764.
Verified: 143 core tests, freeze test. Not verified: aarch64 check (no platform code changed), APK, phone.
Next: one field session (Pause/Resume with screen off, reboot, ride, 30 min screen off), then one report.

## Release candidate 1 (2026-12-23)
User decision: field tests happen after receiving the final version, so this is a release candidate, not a tested
final. Changed: `android:allowBackup="false"` (Android could back the app data, including GPS routes, up to the
cloud), corrected the step-counter help text. versionCode 16842765.
Verified: 143 core tests, freeze test, javac, aarch64 Android `cargo check`. Not verified: APK build, phone.
Never checked on a phone: notification Pause/Resume, reboot recovery, long screen-off counting, vehicle ride,
event log, Location-off button. Unknown: whether the 43 steps dropped by the GPS check were real; battery use.
No wake lock (needs phone data). Next: the user's field session, then fix what the report shows.

## RC1 phone report and RC2: GPS no longer drops steps (2026-12-24)
Real device: a counted 100 steps gave 98. Later, light indoor walking did not show. Report: hardware counter rose
66 after 454; 51 were recovered at a process restart, 15 were held by the GPS walk check (GPS said standing).
Changed (user decision: every walk must count): the walk check no longer holds or drops steps; GPS is used only for
pace and the route. Shaking is rejected by the motion filter only, so walk-like shaking outdoors may now count more.
versionCode 16842766. Verified: 141 core tests, freeze test. Not verified: APK, phone, aarch64 check (no platform
code changed).
Still true: swiping the app away stops the process (`stopWithTask="true"`); the hardware counter's same-day rise is
added when the app is opened again (10 steps or more), not across midnight. Indoor movement smaller than GPS accuracy draws no route.
Next, if the user agrees: counting that keeps running after the app is swiped away (the service owns the sensors).

## RC3: counting goes on after the app is swiped away (2026-12-24)
While counting is on, `android_main` no longer exits when the window closes and the service has
`stopWithTask="false"`, so sensors, journal, vehicle check and GPS keep running. The next launch in that process saves
the route and journal, then `RestartActivity` (process `:restart`) kills it and opens a fresh one. With counting off
the process still exits. versionCode 16842767.
Verified: 141 core tests, freeze test, javac, aarch64 Android `cargo check`. NOT verified: any of this lifecycle on a
phone (no test can cover it here), APK build. Route points and vehicle km made while swiped away are only saved on
the next launch (vehicle km not at all); a phone that kills the process still falls back to counter recovery.
Check: swipe away, walk 100, reopen: about 100 added, no crash, and the event log shows no "Recovered".

## RC4: vehicle km survives the restart (2026-12-24)
Review of RC3: the route is already saved from the GPS callback (the RC3 note saying otherwise was wrong). Vehicle km
made while swiped away stayed in memory and was lost at the restart; `save_before_restart` now adds it to the open day
(`storage::add_vehicle_km`, tested). Still lost if the phone kills the process, or after a day change.
versionCode 16842768. Verified: 142 core tests, freeze test, aarch64 `cargo check`. Not verified: APK, phone
(the whole RC3 swipe-away lifecycle is still untested). Next: phone results before any further change.

## RC5: steps before the first counter reading (2026-12-26)
Phone (RC4, apparently a fresh install, Location off): two counted 100-step walks gave 83 then 98. Counter rise, session,
taken and added were all 181, so nothing was dropped after the first counter reading. Suspected, NOT confirmed: the
counter's first reading is only a baseline; if it arrives after walking starts, those steps are lost. Reproduced in a
test (17 expected, 5 counted) and fixed: detector steps seen before the first reading are added. Diagnostics line
"Counted before the first counter reading: N" will show whether this happens on the phone; if it stays 0 and the first
walk is still short, the cause is elsewhere (likely the pedometer's own warm-up). Swipe-away counting is still untested.
versionCode 16842769. Verified: 143 core tests, freeze test. Not verified: APK, phone.

## v1.0.0 Final (2026-12-27)
The user asked for this to be the final source. Added: a partial wake lock in TrackingService while counting (released
on pause and stop; the user chose this without battery data), and `core/tests/virtual_walker.rs`. Anti-fake tuning
is dropped (user decision: it risks real steps). versionCode 16842770.
Simulated (modelled sensors): walking, running, 30 min undelivered, app killed, pause/resume and shaking match
the walked steps, except 3 short when the counter answers late and 3 short when walking right after a hard shake.
Verified: 143 core tests, 4 virtual walker tests, freeze test, javac, aarch64 `cargo check`.
Not verified on a phone: APK of this version, wake lock and its battery use, swipe-away counting, first-walk fix,
notification Pause/Resume, reboot recovery, vehicle ride.
