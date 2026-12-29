# UI v3 port (started 2026-12-29) — read this first

Visual spec: `docs/ui-v3/preview.html` (replaces ui-v2). Brand rule unchanged: logo, splash and wordmark stay.

Phase 1 DONE: colours, Roboto + Lora fonts, neutral glow, dock colours, Home header, step dial (wave fill),
press-and-hold start/pause button, Route/Training/Journal shortcuts (`ui/screens/home_top.slint`).
The older Home cards stay below until their new places are built.

Phase 2 DONE: Home day card, Today's tasks, Water shortcut and Water card on Stats (state.water / water_on). Core, freeze and 10/10 gesture checks pass; not tried on a phone. Known: older Home cards (countdown, step details, route, milestones, tiles, trend, training, journal) still sit under the tasks until their new places are built.

Phase 3 DONE: 5-tab dock (Targets is the To-do half of Goals; screen index 3 kept), Goals and Train screens restyled, Quick start on Train, white-thumb segmented control, Roboto page titles. Core, freeze and 10/10 gesture checks pass; not tried on a phone. Next: (4) Stats, Profile, Settings; (5) setup, login; (6) sheets, sub-pages; (7) animations, move the old Home cards.

Phase 4a DONE (Stats): Activity / Discipline / Records tabs as in the preview. Home trend, milestones and journal are
also shown there (`screens/trend.slint` is shared). Core change (history only, no counting change): `State.step_days`
(last 30 days) and `total_steps` are saved when the date rolls over, for "Steps this week" and all-time steps; days
before this version are not known. Preview items with no data behind them: Insights "Best day" and "Hardest rule"
(rule history is not stored), replaced by Completion, Days to go, 7-day average and Best score. 144 core tests,
4 walker, freeze and 10/10 gestures pass; headless screenshots checked; not tried on a phone.
Also changed for all screens: numbers use Roboto 400 (preview --num), card radius 24, solid progress bars.

Phase 4b DONE (Profile): back button, scalloped hero, Weight/Height/BMI/Daily goal tiles, 5 badges (7/30/90/180/365,
now matching the badge tap), All time = steps, distance, rules done, journal. "Days done" and "challenges won" moved to
the Achievements header. All-time steps count only from this version on.

Phase 4c DONE (Settings): Head with back button, scalloped "How your days work" hero, grouped rows, teal toggles
(all toggles). All old rows kept. The preview's "My plan" group (Goal, Challenge length, Target increase) opens the
setup flow, which does not exist yet: add it in Phase 5 with setup.
**Next: Phase 5 (setup, login).** 144 core + 4 walker tests, freeze and 10/10 gestures pass. Not tried on a phone.
Test command needs RUSTDOC=rustdoc-1.97 as well as RUSTC=rustc-1.97.

Phase 5a DONE (login): preview layout (plain fields, chips in every mode, grey glow, light Guest button); wordmark,
tagline and splash unchanged. Next: 5b setup flow + Settings "My plan".

Phase 5b DONE (setup): 3 steps after Guest (`controller/setup.rs`, `screens/setup.slint`), again from Settings → My
plan (keeps progress; "Hold to save plan"). Step 2 also offers Lifetime (∞), which the preview lacks. NEW behaviour from
the preview, in core: "Raise my target" (0/1/2%) raises the step goal when the date changes after a reached day, up to
twice the chosen goal (max 15,000; 9,000 from age 60). New saved fields: age, goal_type, goal_inc, goal_base. Phones
already onboarded do not see setup unless opened from Settings. 145 core + 4 walker, freeze, 10/10 gestures pass; not
tried on a phone (number keyboards in setup are untested).
**Next: Phase 6 (bottom sheets, sub-pages), then 7 (animations, move old Home cards).**

Phase 6a DONE (bottom sheets, `ui/sheets.slint`): v3 grab handle and veil; press-and-hold saves (height, step goal, weight
goal, remove goal); field captions removed; segmented controls for length (14/30/60/75/90), target category and mood;
New challenge also lists the popular ones with Join; new accent, abandon, share, streak-reset and day-complete looks.
145 core + 4 walker, freeze and 10/10 gestures pass; 8 sheets checked in headless screenshots, the others were not
looked at. Not tried on a phone. Not ported: the preview's "Add a task" sheet (the app has no per-challenge task list).
Phase 6b DONE (sub-pages): reminders, challenge detail (scalloped hero, hold to complete day), library, exercise,
history, saved workout and live workout (− value + pills, orange rest bar), body, training stats. 145 core + 4 walker,
freeze and 10/10 gestures pass; headless screenshots checked. Not tried on a phone. Small differences left: History
shows "This month" where the preview shows "Sets"; detail milestones and exercise numbers keep the app's own labels.
**Phase 6 is finished.**

Phase 7a DONE (old Home cards): Home is now header, step dial, shortcuts, day card, midnight warning (kept, not in the
preview) and today's tasks. New "Route & analysis" page (`screens/route.slint`, `refresh_analysis` in
`controller/stats.rs`) from the Route shortcut, holding the period totals plus the route map and the step counter card
(vehicle ride, floors, height). Milestones, tiles, trend, training and journal were already on Stats. Periods only go
back over the saved days (max 30). Not ported: the preview's route share card and Start/Finish map art.
Phase 7b DONE (animations): check marks pop, weekly step bars and route bars grow in, History / Body / saved workout
rise in card by card. Already there from earlier phases: page entrance, ring draw, dial wave, sheets, toast, confetti,
progress bars. 145 core + 4 walker, freeze and 10/10 gestures pass (graph scrub checks now run on Stats). The new motion
has not been watched on a real screen (stills only). Also fixed: the no-swipe band now applies on Stats only.
**All 7 phases are done. Next: build the APK, try it on a phone, fix what the user reports.** Still unverified: APK
build, aarch64 check, anything on a phone.

Verified: 143 core + 4 walker tests, freeze test, 10/10 gesture checks, headless screenshots of Home.
Not verified: APK build, aarch64 check, anything on a phone (wave frame rate and battery, hold feel).
Fonts from @fontsource (Roboto, Lora); add their licence files before release.

---

# UI v2 port (started 2026-12-27) — read this first

Goal and rules: `masterprompt.md`. Visual spec: `docs/ui-v2/preview.html`.

| Phase | Content | State |
|---|---|---|
| 1 | Fonts, theme, shared components, dock, glow, toast, entrance animation, Home | DONE (tests pass, headless screenshot checked; not tried on a phone) |
| 2 | Goals, Train, Targets, Stats, Profile | DONE (tests pass, headless screenshots checked; Goals "Explore" tab not screenshotted) |
| 3 | Login, Detail, Library, Exercise, Workout, History, Session, Body, TrainStats, Settings, Reminders | DONE (tests pass, headless screenshots checked) |
| 4 | All bottom sheets (`ui/sheets.slint`) | DONE (slide up/down, tall sheets scroll, drag handle to close; tests pass, screenshots checked; gestures not tried on a device) |
| 5 | Swipes, sheet drag, hold-to-complete, confetti, list animations, final checks | DONE (10/10 synthetic touch checks in `examples/gestures.rs`; not tried on a phone) |

Behaviour changes the preview introduced (user approved "same as preview"):
"Complete day" is press-and-hold; Home avatar opens Profile (was Stats); trend "Details" opens Stats (was Targets).
Baseline before the port: all tests passed.

All five phases are done. Next: whatever the user asks after trying the APK on a phone.

Phase 5 details:
- Swipe left/right changes tab (off over the Home trend graph); swipe from the left edge goes back on inner pages.
- Lists update rows in place (`sync()` in controller.rs) so toggles and check marks animate.
- Home rings scroll to their section with easing.
- Fixed: entrance animation timer restarted its own delay, leaving cards invisible (also affected the phase 1-4 zips).
  Arm delayed animations with a bool, never with a timer keyed on the animated value.

Not verified: APK build, anything on a real device (frame rate, blur/shadow cost, gestures, keyboard).
Differences from the preview: real logo/splash/wordmark; a tab swipe has no sideways page slide (cards rise in instead).

Checks: `LAZBORING_DATA=<fresh dir> cargo run -p lazboring --example gestures`.
Brand frozen: `ui/splash.slint` and the login wordmark/tagline stay as in the original.
Login background photo (`images/login-bg.jpg`) is no longer used: flat preview background with accent glow (file kept).
Screenshots: `LAZBORING_DATA=/tmp/lz SHOT_MS=600 cargo run -p lazboring --example shot -- shots` (390x844 raw RGBA files).

---

# Lazboring handoff (updated 2026-12-23, Stage 4B + diagnostics)

## v1.0.0 Final (2026-12-27)
The user asked for this to be the final source. Added: a partial wake lock in TrackingService while counting (released
on pause and stop; the user chose this without battery data), and `core/tests/virtual_walker.rs`. Anti-fake tuning
is dropped (user decision: it risks real steps). versionCode 16842770.
Simulated (modelled sensors): walking, running, 30 min undelivered, app killed, pause/resume and shaking match
the walked steps, except 3 short when the counter answers late and 3 short when walking right after a hard shake.
Verified: 143 core tests, 4 virtual walker tests, freeze test, javac, aarch64 `cargo check`.
Not verified on a phone: APK of this version, wake lock and its battery use, swipe-away counting, first-walk fix,
notification Pause/Resume, reboot recovery, vehicle ride.

Latest source: `Lazboring-v1.0.0-Final.zip`.

## RC5: steps before the first counter reading (2026-12-26)
Phone (RC4, apparently a fresh install, Location off): two counted 100-step walks gave 83 then 98. Counter rise, session,
taken and added were all 181, so nothing was dropped after the first counter reading. Suspected, NOT confirmed: the
counter's first reading is only a baseline; if it arrives after walking starts, those steps are lost. Reproduced in a
test (17 expected, 5 counted) and fixed: detector steps seen before the first reading are added. Diagnostics line
"Counted before the first counter reading: N" will show whether this happens on the phone; if it stays 0 and the first
walk is still short, the cause is elsewhere (likely the pedometer's own warm-up). Swipe-away counting is still untested.
versionCode 16842769. Verified: 143 core tests, freeze test. Not verified: APK, phone.

Latest source: `Lazboring-v1.0.0-Final.zip`.

## RC4: vehicle km survives the restart (2026-12-24)
Review of RC3: the route is already saved from the GPS callback (the RC3 note saying otherwise was wrong). Vehicle km
made while swiped away stayed in memory and was lost at the restart; `save_before_restart` now adds it to the open day
(`storage::add_vehicle_km`, tested). Still lost if the phone kills the process, or after a day change.
versionCode 16842768. Verified: 142 core tests, freeze test, aarch64 `cargo check`. Not verified: APK, phone
(the whole RC3 swipe-away lifecycle is still untested). Next: phone results before any further change.

Latest source: `Lazboring-v1.0.0-Final.zip`.

## RC3: counting goes on after the app is swiped away (2026-12-24)
While counting is on, `android_main` no longer exits when the window closes and the service has
`stopWithTask="false"`, so sensors, journal, vehicle check and GPS keep running. The next launch in that process saves
the route and journal, then `RestartActivity` (process `:restart`) kills it and opens a fresh one. With counting off
the process still exits. versionCode 16842767.
Verified: 141 core tests, freeze test, javac, aarch64 Android `cargo check`. NOT verified: any of this lifecycle on a
phone (no test can cover it here), APK build. Route points and vehicle km made while swiped away are only saved on
the next launch (vehicle km not at all); a phone that kills the process still falls back to counter recovery.
Check: swipe away, walk 100, reopen: about 100 added, no crash, and the event log shows no "Recovered".

Latest source: `Lazboring-v1.0.0-Final.zip`.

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

Latest source: `Lazboring-v1.0.0-Final.zip`.

## Release candidate 1 (2026-12-23)
User decision: field tests happen after receiving the final version, so this is a release candidate, not a tested
final. Changed: `android:allowBackup="false"` (Android could back the app data, including GPS routes, up to the
cloud), corrected the step-counter help text. versionCode 16842765.
Verified: 143 core tests, freeze test, javac, aarch64 Android `cargo check`. Not verified: APK build, phone.
Never checked on a phone: notification Pause/Resume, reboot recovery, long screen-off counting, vehicle ride,
event log, Location-off button. Unknown: whether the 43 steps dropped by the GPS check were real; battery use.
No wake lock (needs phone data). Next: the user's field session, then fix what the report shows.

Latest source: `Lazboring-v1.0.0-Final.zip`.

## Event log for field tests (2026-12-23)
`core/src/events.rs` + `State.events` (last 150 lines, saved): counting on/off, notification Pause/Resume,
vehicle pause/end, Location off/on, recovered steps, GPS-check drops, screen-timer gaps of 60 s or more. Each line
has the time and the steps counted so far. The newest 60 are in Sensor diagnostics. Lines from other threads are
saved at the next timer tick, so they are lost if the process dies before it. versionCode 16842764.
Verified: 143 core tests, freeze test. Not verified: aarch64 check (no platform code changed), APK, phone.
Next: one field session (Pause/Resume with screen off, reboot, ride, 30 min screen off), then one report.

Latest source: `Lazboring-v1.0.0-Final.zip`.

## Phone result: route works on the phone; clearer distance labels (2026-12-23)
Real device (OPPO CPH2669): 1,423 steps on Home; route drawn, 0.88 km GPS against 1.00 km from steps (x 0.71 m);
1,152 usable fixes, best +-4 m, 0 gaps, longest timer gap 1 s. Report adds up: rise 1458 + 20 recovered = 1478
(the 20 is inferred from the code) = taken 1466 + pending 12; 1466 - 43 dropped by GPS check = 1423.
Not known: whether the 43 dropped steps were real. Vehicle route untested (no ride yet).
Changed: "Walk (from steps)" and "Walking (GPS)" labels, status line wording, diagnostics "Recovered after a
restart". versionCode 16842763. Verified: 141 core tests, freeze test. Not verified: APK, phone.
Next: user's Pause/Resume and reboot checks (3B), a real vehicle ride (4B), whether the 43 drops were real walking.

Latest source: `Lazboring-v1.0.0-Final.zip`.

## Phone report on diagnostics build + Location-off notice (2026-12-23)
User: a counted 100-step walk was counted correctly. Diagnostics: all four sensors registered and delivering,
no fallback, counter rise 147 = taken 144 + pending 3, largest counter jump 15. "Phone GPS switch: off" and
0 GPS fixes: that is why no route was drawn in this run. Route, vehicle detection and GPS walk check are untested.
The older 114 vs 103 gap did not show this time; its cause was never confirmed.
Added: Route card and start toast say when Location is off, with a "Turn on Location" button. versionCode 16842762.
Verified: freeze test, aarch64 Android `cargo check` (stand-in C compiler and d8). Not verified: APK, phone.
Next: Location on, outdoor 200 m with a turn (4A/4B); then 3B-a (screen off, notification Pause/Resume) and 3B-b (reboot).

Latest source: `Lazboring-v1.0.0-Final.zip`.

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

Latest source: `Lazboring-v1.0.0-Final.zip`.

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

Latest source: `Lazboring-Stage4B-route-map.zip`.

## Stage 4A: ride route recording and storage (2026-12-23)
Bike rides record a route (`crates/core/src/route.rs`), one file per ride in `routes/` beside state.json, written
every 10 s from the GPS callback and on stop; same filter as ride distance; jumps and signal holes break the line;
under 20 m is not kept. Turning step counting off during a ride keeps the service. Diagnostics shows saved routes
(no coordinates). versionCode 16842759. No walk routes, no drawing (4B). Coordinates are not exported.
Known: background recording needs step counting on; if counting is turned off mid-ride the notification still says
"Step counting is on".
Verified: 141 core tests (simulated), freeze test now also records and saves a simulated ride, desktop check.
Not verified: APK build, a real ride, screen-off GPS. 3B-a, b, c phone checks are still not done.

Latest source: `Lazboring-Stage4A-routes.zip`.

## First phone result of Stage 3B + diagnostics (2026-12-23)
Phone (OPPO CPH2669, Android 14): no freeze. 100 counted steps, Home showed 95; diagnostics about 30 s later:
session 105, counter rise 105, nothing dropped by shake, motion or GPS filters, longest timer gap 1 s.
Home value at report time was not recorded, so the cause of 95 is NOT known. Candidates: first counter reading is
only a baseline, late counter batches, GPS hold. Sensors are all non-wakeup; the gyroscope is a virtual
"pseudo-gyro" (weaker shake evidence). No counting change.
Added: diagnostics lines "Steps shown on Home today" and "waiting" (GPS hold). Fixed a missing-glyph box beside
the step goal. versionCode 16842758. Verified: 137 core tests, freeze test, desktop check. Not verified: APK, phone.

Latest source: `Lazboring-Stage3B-diagnostics.zip`.

## App freeze fix (2026-12-23)
Phone report: "Lazboring isn't responding" after allowing permissions and starting counting.
Cause (reproduced on desktop): `diagnostics_text` locked the GPS walk mutex twice in one `format!`, so the screen
thread waited on itself. It runs by itself 5 timer ticks after launch. Fixed; the Java sensor report is also read
before taking the fusion lock. The screen now redraws as soon as counting starts. versionCode 16842757.
Verified: `cargo test -p lazboring --test freeze` (new; froze before the fix, passes after; not part of CI),
137 core tests, desktop `cargo check`. Not verified: APK build of this change, phone. Java and `android.rs` unchanged.
Lesson: `cargo check` cannot find this; run the freeze test after any controller change.

Latest source: `Lazboring-Stage3B-freezefix.zip`. Next: phone check, see `NEXT_CLAUDE_PROMPT.txt`. Older notes follow.

Test build (2026-12-22): the first CI run stopped because the signing secrets were missing (core tests passed). Without secrets CI now builds `Lazboring-TEST.apk` (package suffix `.test`, temporary key, not for release). The permanent key is still required for release and was not found on the user's phone. The Android build itself has not yet run in CI.

Build fix (2026-12-22): the second CI run failed in Slint's build script (`No Android platforms found`) because cargo-ndk exports `ANDROID_PLATFORM=26`. The workflow now sets `ANDROID_JAR` to the android-34 jar and `build.rs` honours it. Latest source: `Lazboring-Stage3A-buildfix.zip`. Not yet confirmed by CI.

The sections below are the current brief, identical to `NEXT_CLAUDE_PROMPT_Stage3B.txt`.

Checked (2026-12-22): 119 core tests pass; all Java compiles against an Android 34 jar; `cargo check --target aarch64-linux-android` passes on the real dependencies (C compiler and d8 were stand-ins, so nothing was linked or dexed). No APK build, no phone test.

Location fix (same date): 119 core tests pass on the workspace; `android.rs` type-checked on the host with stubs for `slint::android` (the Android target, SDK and javac jar were not available); manifest parses. Java unchanged and not recompiled. All GitHub Action tags used by the workflow exist.

Fixes (not seen on a device): the tracking service is started with `startService` to avoid the start-foreground timeout crash; CI sets `LAZBORING_REQUIRE_DEX` so a failed Java bridge fails the build.

# Lazboring: continuation brief (after Stage 3A, next is Stage 3B)

You are the senior Android/Rust engineer taking over my app. Write to me in Bengali, briefly. Work carefully, step by step, and spend as few tokens as you can without skipping verification.

## Files attached
1. `Lazboring-00-original.zip`: my oldest main source, before any tracking work. Reference only.
2. `Lazboring-Stage3A-locationfix.zip`: the latest source. All work happens on this one.
I may also attach a GitHub Actions log and phone test results.

## The app
Offline habit and fitness tracker (challenges, targets, streaks, workouts, body, bike ride). Rust + Slint in a NativeActivity, no WebView. Package `dev.nilkons.lazboring`. Build: cargo ndk, then Gradle (`android-gradle/`), via `.github/workflows/build-android.yml`, signed with my permanent key from 4 GitHub Secrets.

## Product goal
Accurate step counting that rejects fake movement; vehicle detection with auto pause/resume and manual control; background tracking; offline GPS routes with a locally drawn line; local storage and diagnostics.

## Map
- `crates/core/src/fusion.rs`: decides which steps count. `sensors.rs`: rhythm gate. `step_counter.rs`: counter deltas. `vehicle.rs`: vehicle state. `engine.rs`, `model.rs`, `storage.rs`: rules and saved data.
- `crates/app/src/controller.rs`: 1 s tick and wiring. `platform/{mod,android,desktop}.rs`: OS access.
- `crates/app/android/java`: SensorBridge and GpsBridge (in-memory dex built by build.rs).
- `android-gradle/app/src/main`: manifest and TrackingService.

## State
- Stage 1 (step detection), 2 (vehicle detection), 3A (keep-alive foreground service): code written, simulated tests only. No APK build has been confirmed and nothing has run on a phone. The Android target type-check and javac pass.
- After 3A (location fix): the manifest and the location request now include COARSE (Android 12+ can ignore a FINE-only request), and starting a bike ride while tracking re-sends the service start so it gains the location type. Not seen on a device. Stage 3B not started: still waiting for the CI log and phone results.
- 3A keeps the process alive only while the app is minimised or the screen is off. Closing the app ends the process (`lib.rs`), because Slint cannot initialise twice. No wake lock: during CPU sleep the step counter fills the gap on wake. Whether the Slint timer ticks in the background is unknown.

## Rules that must hold
- Source order: step detector, accelerometer, counter. Never add counter values on top of detector steps.
- Checkpoint is saved with the totals; recovery is same day, capped at 3.5 steps/s, ignored below 10.
- `flush_old_steps` runs before the day rollover and never writes to an older day than `State.act`.
- GPS speed alone never means vehicle below human limits; walking and running must not pause.
- New saved fields need `#[serde(default)]`. Keep existing features, UI, package name, secret names and signing key (never create a new one). versionCode only increases.
- No Google Play Services, Activity Recognition API, Firebase, Maps, cloud, external APIs or keys. No keystore or password in the source.

## Known weaknesses
Vertical or diagonal shaking with normal rotation can count; recovered steps are not motion-checked; a broken detector plus steady shaking can switch to the accelerometer and count; a bag with almost no rotation may be rejected; slow traffic under 22 km/h is not detected; vehicle events are not saved; vehicle GPS needs location permission already granted; steps held in memory can be lost if the app is closed on a phone without a step counter.

## How to work (in order)
0. Read `HANDOFF.md` and `TRACKING_PLAN.md`. Run `diff -rq` between the two ZIPs. Then run `cargo test --workspace --locked`.
1. Ask me for the CI log and phone results if I did not attach them. A failing build or a Stage 1-3A bug comes first. Do not build new features on a build that has never passed; if I insist, say what is unverified.
2. Stage 3B, one item at a time, each with tests before the next:
   a. Saving and vehicle updates that do not depend on the UI timer (a Rust worker or callbacks from the service; one owner of the state, no double saving).
   b. Notification Pause/Resume buttons wired to the same state.
   c. Restart and reboot recovery where Android allows it, without duplicate services.
   d. Decide on a wake lock from measured gaps and battery use, not by guess.
3. After each item: tests, Java compile, type-check of android.rs (stub if there is no SDK), and a re-read of the diff for threading, lifecycle and permission errors.
4. Later: 4A route recording and storage; 4B route drawing and history; 5 diagnostics, anti-fake tuning from recorded sensor data, battery; 6 field tests and release.

## Token discipline
Search with grep and read only the parts you need. Edit in place. Do not paste code into chat or repeat this brief back. Batch related edits, then run tests once. Keep reports short.

## Honesty
Label simulated, compiled and real-device results separately. Never call something tested or bug-free that you did not check. State what is unfinished.

## Deliver each time
- Full source ZIP named `Lazboring-Stage<part>-<short-name>.zip` (next: `Lazboring-Stage3B-background-state.zip`), without keys.
- Updated `HANDOFF.md`, `TRACKING_PLAN.md`, `README.md`.
- An updated copy of this brief for the following session, named `NEXT_CLAUDE_PROMPT_Stage<next part>.txt`, naming the original ZIP and the new ZIP, inside the ZIP and also as a separate file.
- A short Bengali report: done, tested, not tested, what I must do.

---
# Earlier project notes (some build details may be older than the sections above)
# HANDOFF — Lazboring (OpenGym ফিচার ইন্টিগ্রেশন)

> অবস্থা: **সব কাজ সম্পন্ন** (পরিকল্পিত ধাপ ০–৫ + ধাপ ৬ পরিষ্কার)। নতুন অনুরোধ এলে "ইতিহাস" দেখে সেটাকে "বর্তমান অনুরোধ" হিসেবে শুরু করো; আগের সম্পন্ন কাজ নষ্ট বা পুনরায় করবে না।

## প্রজেক্ট
- **অ্যাপ:** Lazboring — Rust + Slint নেটিভ Android ডিসিপ্লিন ট্র্যাকার (WebView নেই), শুধু Guest/অফলাইন। পারমিশন: VIBRATE, POST_NOTIFICATIONS, ACCESS_FINE_LOCATION, ACTIVITY_RECOGNITION — **INTERNET নেই, যোগ করা যাবে না**। লগইন স্ক্রিনে email/Google ফর্ম আছে কিন্তু শুধু যাচাই করে টোস্ট দেখায়; কাজ করে কেবল Guest।
- **ফাইল:**
  - `crates/core/src/` — UI-মুক্ত লজিক + টেস্ট: `model, engine, storage, clock, format, sensors, auth` (আগের), `catalog` (ক্যাটালগ, ডেটা `crates/core/data/exercises.tsv`), `workout` (Routine/Session/SetRow/BodyEntry/WorkoutState, স্টার্টার প্ল্যান, PR, হিস্টরি এডিট, Body, stats, CSV, রিমাইন্ডার নিয়ম), `onerm` (৭ সূত্র), `plates`, `progression`
  - `crates/app/src/controller.rs` — `act(name, i)` ডিসপ্যাচ, `refresh_*`, UI-তে ডেটা পুশ। অ্যাকশন চেইন: `train_act` → `session_act` → `history_act` → `tools_act` → `body_act` → `stats_act`। ফাইল: `controller/{train,session,history,tools,body,stats}.rs`
  - `crates/app/ui/` — `theme, state, components, sheets, icons (জেনারেটেড), main, splash` + `screens/*.slint` (login, home, challenges, detail, targets, progress, profile, settings, reminders, train, library, exercise, workout, history, session, body, trainstats)
  - `crates/app/src/platform/{mod,android,desktop}.rs`, `android/java/.../GpsBridge.java`, `examples/shot.rs` (হেডলেস স্ক্রিনশট)
  - `tools/`: `core_test.sh`, `gen_icons.py` (icons.slint হাতে এডিট নয়), `build_catalog.py`, `reconstruct_opengym.py`, `rgba2png.py`, `gen_android_icons.py`
  - `docs/prototype/` — ডিজাইন রেফারেন্স (carbon + ember accent)
- **চালানো/পরীক্ষা:**
  - core টেস্ট: `bash tools/core_test.sh` (স্ক্র্যাচ workspace; cargo 1.75-এও চলে — **core-এ 1.75-এর পরের API ব্যবহার করবে না**; `cargo clippy --fix` একবার `is_none_or` বসিয়েছিল, সরানো হয়েছে)
  - কম্পাইল-চেক: `cargo check -p lazboring` (ডেস্কটপ টার্গেট; Rust 1.100.1 + Slint 1.19.1 + Cargo.lock v4 লাগে)
  - স্ক্রিনশট: `LAZBORING_DATA=<tmpdir> cargo run -p lazboring --example shot -- <dir>` (৪৮টি `.rgba`, ~১–২ মিনিট, যেকোনো সপ্তাহের দিনে চলে), তারপর `python3 tools/rgba2png.py <dir>` (Pillow লাগে)
  - ডেস্কটপ: `cargo run -p lazboring --bin lazboring-desktop`; APK: GitHub Actions `build-android.yml` (Gradle + cargo-ndk; signing key আসে GitHub Secrets থেকে)
- **OpenGym সোর্স:** 34টি `PART_XX.txt` zip-এ **নেই**; `tools/reconstruct_opengym.py` আছে। গঠন: `frontend/src/{views,components,lib}`, `catalogue/exercises/*.json` (৬৫৫৪টি ব্যায়াম, মিডিয়া ছাড়া)।

## শেষ যাচাই (ধাপ ৬)
- `tools/core_test.sh`: **96/96 পাস** (cargo 1.75-এ)। `cargo check -p lazboring`: পাস, Rust ও Slint সতর্কতা নেই (`login.slint` `content-height`, shot-scroll `content-y` ঠিক করা)। clippy-র বাকি ৪টি শৈলী-সতর্কতা ইচ্ছা করে রাখা (float `!(a <= b)` তুলনা বদলালে NaN-আচরণ বদলাতে পারে ইত্যাদি)।
- `shot.rs`: ৪৮টি স্ক্রিন/sheet-এর ছবি ত্রুটি ছাড়া তৈরি হয়েছে। এই ধাপে **চোখে দেখা:** Login, Train hub, ওয়ার্কআউট, সামারি, History, Training stats (পরিষ্কারের পর রিগ্রেশন-চেক); ধাপ ৪–৫-এ চোখে দেখা: Home (Training কার্ড), Stats কার্ড, Settings Training/Data সারি, ওয়ার্কআউট (RIR ছাড়া), সেশন এডিটর, Body ও তার sheet, প্লেট/1RM sheet, রিমাইন্ডার sheet। Goals/Detail/Targets/Profile/Reminders/লাইব্রেরি/ডিটেইল/রুটিন এডিটর এই ধাপে ছবি হিসেবে তৈরি হলেও পরিষ্কারের পর আলাদা করে দেখা হয়নি (আগের ধাপে দেখা হয়েছিল)।
- **যাচাই হয়নি:** Android টার্গেট (কম্পাইল/APK/ফোন), আসল ফোনে রিমাইন্ডার নোটিফিকেশন ও ক্লিপবোর্ড কপি, ≥৩০ মিনিটের আসল ওয়ার্কআউটে রুল অটো-টিক (হেডলেস শটে সময় ~০; লজিক `engine` টেস্টে), `tools/build_catalog.py` আসল OpenGym ফাইলে (শুধু বানানো JSON-এ)।

## সিদ্ধান্ত ও সতর্কতা
- OpenGym থেকে **শুধু ডিভাইস-লোকাল ট্রেনিং ফিচার** এসেছে। আনা হয়নি: সার্ভার/passkey/OIDC/sync/admin, AI Coach ও MCP, Apple Watch/Wear/Garmin/Zepp, Health Connect, widgets, ২৭ ভাষা, ব্যায়ামের মিডিয়া ও নির্দেশনা। UI: Lazboring-এর carbon+ember থিম; ৬ ট্যাব (Home, Goals, **Train**, Targets, Stats, Profile)।
- চলমান ফিচার মুছবে না; নতুন `State` ফিল্ড অবশ্যই `#[serde(default)]` (পুরনো সেভ ভাঙা যাবে না)।
- Splash/launch রঙ ইচ্ছা করেই ব্র্যান্ড নেভি #101820। Guest ডেটা `no_backup` ফোল্ডারে; কোনো ডেটা বাইরে যায় না।
- সব ওজন **kg-তে সংরক্ষিত**; `Unit` শুধু দেখানোর রূপান্তর। সপ্তাহের দিন `Date::weekday()` (0 = রবিবার); `WorkoutState.week[d]` = রুটিন id, 0 = বিশ্রাম।
- PR: প্রথমবার করা ব্যায়াম বেসলাইন, PR নয়; ধরন Weight/OneRm/SetVolume; শুধু আগের তারিখের সেশনের সাথে তুলনা। প্রোগ্রেশন: Double ও Linear; টানা ৩ বার ব্যর্থে ১০% deload।
- `State::default()`-এ "Workout 30 minutes" রুল আগে থেকেই `d: true`; অনবোর্ডিং রুল রিসেট করে কি না আলাদা করে যাচাই হয়নি।

## জানা সীমা
- **ক্যাটালগ ৫৩টি স্টার্টার ব্যায়াম** (৬৫৫৪টি নয়; PART ফাইল দিলে `reconstruct_opengym.py` → `build_catalog.py`)। স্টার্টার প্ল্যান ব্যায়াম খোঁজে **নামে**; না মিললে `add_plan` কিছু বদলায় না (টেস্ট `every_starter_plan_resolves_against_the_catalogue`)।
- সুপারসেট `group`/টাইমড সেট/`warmup` সেট করার এডিটর UI নেই (ডেটা ও লজিক আছে)। ওয়ার্কআউটের ভেতরে ব্যায়াম যোগ/ক্রম বদল নেই। "Strength level" ফিচার করা হয়নি।
- রেস্ট টাইমার `rest_end` শুধু মেমোরিতে (অ্যাপ বন্ধ হলে হারায়, ওয়ার্কআউট হারায় না); সময় `SystemTime` থেকে।
- plates: নতুন প্লেটের ওজন যোগ করার UI নেই। ইউনিট বদলালে stock সেটআপ বদলায়, কাস্টম রূপান্তর হয়ে ০.২৫-এ গোল। lb-তে ওজন-ধাপ ৫ lb।
- History: শেষ ১২ সপ্তাহের হিটম্যাপ, তালিকা প্রথমে ৪০টি। পুরনো ওয়ার্কআউট লগ ওয়ার্ম-আপ ছাড়া, সব সেট টিক করা, `secs`/`t0` = 0। সেশনের শেষ সেট/ব্যায়াম মুছলে ব্যায়াম/সেশন মুছে যায়।
- Body: দিনে একটা ওজন এন্ট্রি (আজকের), মাপ সবসময় cm, চার্ট 30/90/সব দিন। BMI লেবেল শুধু মোটামুটি নির্দেশ।
- Stats: 1RM কার্ভ শেষ ৩০ বিন্দু, সেরা লিফট ৮টি, পেশি ১০টি (= ক্যাটালগের `target`); "রিকভারি" মানে শুধু কত দিন আগে শেষ ট্রেন, কোনো স্কোর নেই।
- Modules: Effort বন্ধে RIR কলাম লুকায় (ডেটা থাকে); Plates/Body বন্ধে Train-এর টাইল লুকায়।
- রুল অটো-টিক: নামে `workout` থাকা প্রথম অ-টিক রুল; নামের প্রথম সংখ্যা = ন্যূনতম মিনিট; `secs == 0` সেশনে কিছু নয়। রিমাইন্ডার: নাম `workout` দিয়ে শুরু হলে ট্রেন করা/বিশ্রামের দিনে বাজে না (`WorkoutState::reminder_due`)।
- Export: JSON-এ `train` আছে; CSV ক্লিপবোর্ডে কপি (ফাইল সেভ/import নেই)।
- controller-এর জন্য Rust টেস্ট নেই (যাচাই `shot.rs` স্ক্রিনশটে); `on_act` এখন `try_borrow_mut` — controller ব্যস্ত থাকলে ওই কলব্যাক বাদ যায় (ইচ্ছাকৃত)। `AppState.shot-scroll` শুধু স্ক্রিনশট-হুক।
- Detail শুধু featured challenge দেখায়; sheet drag-to-dismiss নেই।

## ইতিহাস
- আপডেট ১–২: অ্যাপের নাম Lazboring; নেটিভ Slint লগইন (শুধু Guest, ডেটা ফোনে)।
- আপডেট ৩: docs/prototype-র সব মেনু হুবহু নেটিভে; পুরনো সবুজ রঙ ও অব্যবহৃত state সরানো।
- **অনুরোধ (OpenGym ইন্টিগ্রেশন):** ব্যবহারকারীর মূল অ্যাপ Blutheist/Lazboring; OpenGym-এর সব ফিচার Lazboring-এর থিমে (OpenGym-এর থিম নয়) ঢোকানো, কোথায়/কোন মেনুতে তা নিজে সিদ্ধান্ত নিয়ে প্রফেশনাল ডেভেলপার+UI ডিজাইনারের মতো সোর্স আপডেট। কাজের নিয়ম: ছোট ধাপ, প্রতি ধাপে পরীক্ষা + HANDOFF + zip; চলমান ফিচার না জিজ্ঞেস করে মুছবে না; অপরীক্ষিত কিছুকে "পরীক্ষিত" লিখবে না।
- ধাপ ০: দুই প্রজেক্ট পড়া, OpenGym পুনর্গঠন, পরিকল্পনা। ধাপ ১: core — ক্যাটালগ (৫৩), workout মডেল, 1RM, প্লেট, প্রোগ্রেশন, PR, `State.train`। ধাপ ২: Train ট্যাব (hub, লাইব্রেরি, ডিটেইল, রুটিন এডিটর, স্টার্টার প্ল্যান, সাপ্তাহিক সূচি); icons.slint/জেনারেটর অমিল ঠিক।
- ধাপ ৩: অ্যাক্টিভ ওয়ার্কআউট (সেট লগ, রেস্ট টাইমার, লাইভ PR, সামারি, ডিসকার্ড, রিজিউম)। ধাপ ৪: History (হিটম্যাপ, সেশন এডিটর, পুরনো ওয়ার্কআউট লগ), Body, প্লেট ও 1RM ক্যালকুলেটর, ইউনিট ও প্লেট সেটআপ।
- ধাপ ৫: Training stats, Stats ও Home কার্ড, Modules সুইচ, রুল অটো-টিক, ওয়ার্কআউট রিমাইন্ডার, export-এ train ডেটা ও CSV। ধাপ ৬: কোড পরিষ্কার (clippy সংশোধন, Slint deprecated সতর্কতা), README/HANDOFF সংক্ষিপ্ত, চূড়ান্ত যাচাই। HANDOFF সংশোধন (সময়ের সাথে): পারমিশন/লগইন-আচরণ স্পষ্ট, `cargo check` অযাচাইকৃত দাবি ভুল ছিল, README `welcome` → `login`।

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

## Touch, shortcuts and haptics (2026-12-29)
- Home shortcuts and every `TapCard` had their TouchArea inside the card's layout (no height). `Card` now owns a
  full-card TouchArea outside the layout (`tappable`/`tapped`); an empty `Rectangle` keeps the old spacing.
- Press delay: `vendor/i-slint-core` (1.19.1) with `FORWARD_DELAY` 100ms -> 0, via `[patch.crates-io]`.
- Step button hold: vibration at start, light pulses, firm one on completion (`haptic` action, follows the setting).
- Faster press-in and page entrance animations. versionCode 16842772.
Verified: 149 core tests, freeze test, 16 gesture checks (with LAZBORING_SIMULATE_STEPS=1), 65 screenshots match
the previous build (only confetti differs). Not verified: APK build, vibration and smoothness on a phone.
