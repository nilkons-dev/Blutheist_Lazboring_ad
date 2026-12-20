# HANDOFF — Lazboring (OpenGym ফিচার ইন্টিগ্রেশন)

> অবস্থা: **ধাপ ৫ সম্পন্ন (Stats ইন্টিগ্রেশন, Modules সুইচ, Home কার্ড, রুল অটো-টিক, ওয়ার্কআউট রিমাইন্ডার, export)**। পরের কাজ **ধাপ ৬ (পরিষ্কার, README/HANDOFF সংক্ষিপ্ত, শেষ zip)**।

## প্রজেক্ট
- **অ্যাপ:** Lazboring — Rust + Slint নেটিভ Android ডিসিপ্লিন ট্র্যাকার (WebView নেই), শুধু Guest/অফলাইন, INTERNET পারমিশন নেই (আছে: VIBRATE, POST_NOTIFICATIONS, ACCESS_FINE_LOCATION, ACTIVITY_RECOGNITION)। লগইন স্ক্রিনে email/Google ফর্ম আছে কিন্তু শুধু যাচাই করে টোস্ট দেখায়; কাজ করে কেবল Guest।
- **গুরুত্বপূর্ণ ফাইল:**
  - `crates/core/src/{model,engine,storage,clock,format,sensors,auth}.rs` — UI-মুক্ত লজিক + টেস্ট
  - **ধাপ ৫:** `controller/stats.rs` (`stats_act`, `refresh_trainstats`, `refresh_home_train`; চেইনের শেষ: `body_act` → `stats_act`), স্ক্রিন `ui/screens/trainstats.slint` (সাপ্তাহিক ভলিউম ১২ সপ্তাহ, সেরা লিফট + বাছাই করা লিফটের 1RM কার্ভ, শেষ ৭ দিনের পেশি-সেট ও কবে শেষ ট্রেন হয়েছে), Stats ট্যাবে Training কার্ড (Details →), Home-এ Training কার্ড (আজকের রুটিন/শেষ সেশন), Settings → Training-এ Modules টগল (Effort RIR / Plate calculator / Body tracking) ও Workout reminder, Data-তে Export workouts (CSV); core: `WorkoutState::{weekly_volume, best_1rm_series, lifts_ranked, muscle_sets, reminder_due, workout_csv}`, `Engine::auto_tick_workout`, `export_json`-এ `train` যোগ, `SetRow::counts` এখন `pub`
  - **ধাপ ৪:** `controller/{history,body,tools}.rs` (অ্যাকশন চেইন: `session_act` → `history_act` → `tools_act` → `body_act`; `refresh_history/body/tools` `refresh_all`-এ), `ui/screens/{history,session,body}.slint`, sheet `past-log, sess-del, body-log, body-goal, measure, plates, plate-setup, onerm` (`sheets.slint`), Train hub-এ টুল সারি (History/Body/Plates/1RM), Settings-এ Training গ্রুপ (Units, Plates & bar, 1RM formula), core: `WorkoutState::{sessions_desc, adjust_set, remove_set, move_session, log_past, work_sets_on, set_body_kg, set_body_cm, remove_body, kg_series, cm_series, set_unit}`, `bmi_label`, `MEASURES`, `PlateSetup::{nudge_plate, nudge_bar, converted, is_stock}`
  - **ধাপ ৩:** `controller/session.rs` (শুরু/চালিয়ে যাওয়া, সেট লগ, রেস্ট টাইমার, PR টোস্ট, ফিনিশ/ডিসকার্ড), `ui/screens/workout.slint`, sheet `wk-discard`/`wk-summary`, state.slint-এর "active workout" অংশ
  - **ধাপ ২ (UI):** `crates/app/src/controller/train.rs` (Train অ্যাকশন + refresh; `Ctrl.tr: TrainUi`), `ui/screens/{train,library,exercise}.slint`, নতুন sheet `routine/day/plans` (`sheets.slint`), `state.slint`-এর নিচের "train/library/exercise/editor" অংশ
  - **নতুন (ধাপ ১):** `catalog.rs` (ব্যায়াম ক্যাটালগ), `workout.rs` (Routine/Session/SetRow/BodyEntry/WorkoutState, স্টার্টার প্ল্যান, PR), `onerm.rs`, `plates.rs`, `progression.rs`; ডেটা `crates/core/data/exercises.tsv`; টুল `tools/build_catalog.py`
  - `crates/app/src/controller.rs` — `act(name, i)` ডিসপ্যাচ, `refresh_*` ফাংশন, UI-তে ডেটা পুশ
  - `crates/app/ui/{theme,state,components,sheets,icons,main,splash}.slint`, `ui/screens/*.slint`
  - `crates/app/src/platform/{mod,android,desktop}.rs` (JNI/NDK বনাম ডেস্কটপ), `android/java/.../GpsBridge.java`, `examples/shot.rs` (হেডলেস স্ক্রিনশট)
  - `tools/gen_icons.py` — আইকন জেনারেটর (icons.slint হাতে এডিট করা যাবে না)
  - `docs/prototype/` — ডিজাইন রেফারেন্স (carbon + ember accent)
- **চালানো/পরীক্ষা:**
  - core টেস্ট: `tools/core_test.sh` (স্ক্র্যাচ workspace ব্যবহার করে, পুরনো cargo-তেও চলে; নতুন কোডে 1.75-এর পরের API ব্যবহার করা হয়নি)
  - পুরো কম্পাইল-চেক: `cargo check -p lazboring` (ডেস্কটপ টার্গেট) — Rust 1.100.1 + Slint 1.19.1 + Cargo.lock v4 পরিবেশে ধাপ ৪-এর শেষেও **পাস করেছে**, Rust সতর্কতা নেই (শুধু `login.slint:129`-এ `viewport-height` deprecated সতর্কতা)। পুরনো rustc-তে এটা চলে না; apt-এর cargo 1.75-এ শুধু `core_test.sh` চলে।
  - স্ক্রিনশট: `cargo run -p lazboring --example shot -- <dir>` (`LAZBORING_DATA=<tmpdir>` দিয়ে, ৪২টি `.rgba`, প্রায় ২ মিনিট), তারপর `python3 tools/rgba2png.py <dir>` (Pillow লাগে) → PNG।
  - ডেস্কটপ: `cargo run -p lazboring --bin lazboring-desktop`; APK: GitHub Actions `build-android.yml`
- **OpenGym সোর্স:** ব্যবহারকারী 34টি `PART_XX.txt` দিয়েছিলেন, কিন্তু সেগুলো **zip-এ নেই**। পুনর্গঠনের স্ক্রিপ্ট `tools/reconstruct_opengym.py` zip-এ আগে থেকেই আছে। গঠন: `frontend/src/{views,components,lib}` (React), `catalogue/exercises/*.json` (৬৫৫৪টি ব্যায়াম, মিডিয়া ছাড়া)।

## বর্তমান অনুরোধ (হুবহু)
> আমি আমার অ্যাপ্লিকেশনের সোর্স কোড দিলাম।
> আমি যা পরিবর্তন করতে চাই: [ আমার মেইন অ্যাপ্লিকেশনটা হলো ব্লু থিস্ট, ল্যাস বোরিং, এইটা নিয়ে কাজ করতে চাই। এবং ওপেন জিমের যে সোর্স কোডটা দেওয়া আছে, ওপেন জিমের ওই অ্যাপ্লিকেশনের ভিতর যেসব ফিচার আছে সেই সকল ফিচারগুলো আমার ল্যাস বোরিং অ্যাপ্লিকেশনটার ভিতর ঢুকাতে চাই। এবং ফিচারগুলো কোথায়, কোন ফিচারটা ঢুকালে বেটার হবে বা অন্য কোনো মেনু তৈরি করা লাগবে কিনা, এই সমস্ত কিছু নিজে থেকে সিদ্ধান্ত নিয়ে একজন প্রফেশনাল ডেভেলপারের মতো, প্রফেশনাল ইউআই ডিজাইনারের মতো এবং প্রফেশনাল অ্যাপ্লিকেশন ডেভেলপারের মতো ভাবে সোর্স কোডটি আপডেট করে দাও। অ্যাপ্লিকেশনের ভিতর যে নতুন ফিচারগুলো অ্যাড করবা সেই প্রত্যেকটা ফিচার যেন আমার লাইব্রেরি অ্যাপ্লিকেশনের যে মেইন থিম আছে সেই থিমের সাথেই ম্যাচ করে থাকে। ওপেন জিমের থিম ইউজ করবা না, ওপেন জিমের শুধুমাত্র ফিচারগুলো ইউজ করবা। ]

কাজের নিয়ম (ব্যবহারকারীর): লিমিট যেকোনো সময় শেষ হতে পারে, তাই অন্য কেউ শুধু শেষ zip থেকে চালিয়ে যেতে পারে এমনভাবে কাজ। কোড বদলানোর আগে পড়ো; ছোট ধাপ (step1, step2…), প্রতি ধাপে পরীক্ষা + HANDOFF আপডেট + নতুন zip; না জিজ্ঞেস করে চলমান ফিচার মুছবে/বদলাবে না; যা পরীক্ষা করোনি তা "পরীক্ষিত" লিখবে না; চ্যাটে ব্যাখ্যা ছোট। সব শেষ হলে HANDOFF ছোট করো (চেকলিস্ট ও পরবর্তী প্রম্পট সরাও, অনুরোধ ২-৫ লাইনে ইতিহাসে, অবস্থা "সব কাজ সম্পন্ন")।

## শেষ হয়েছে
- ধাপ ৩ (পরীক্ষা: `core_test.sh` 76/76 পাস, `cargo check -p lazboring` পাস, `shot.rs` স্ক্রিনশটে পুরো প্রবাহ চোখে দেখা — শুরু, সেট টিক, রেস্ট টাইমার, PR টোস্ট, ফিনিশ সামারি, ডিসকার্ড): Today কার্ড ও রুটিন এডিটরে Start/Resume; সেট টেবিল (ওজন ± , রেপ ±, RIR চক্র None→3→2→1→0, টিক, Add set); ওয়ার্ম-আপ সেট (`RoutineEx.warmup` সত্য হলে ৫০%×৮, ৭৫%×৪); প্রি-ফিল `suggest_for`/`last_sets` থেকে (`WorkoutState::start_session`); রেস্ট টাইমার (±১৫ সেকেন্ড, Skip; সুপারসেটের মাঝে রেস্ট নেই); লাইভ PR (`set_pr`) → টোস্ট+কনফেটি; ফিনিশে শুধু টিক করা সেট সেভ, সামারি sheet (সময়, ভলিউম, সেট, নতুন PR); `active` প্রতি অ্যাকশনে সেভ হয় → অ্যাপ বন্ধ করে খুললে Resume।
- ধাপ ২ (পরীক্ষা: `core_test.sh` 74/74 পাস, `cargo check -p lazboring` পাস, `examples/shot.rs` স্ক্রিনশট চোখে দেখা): ৬-ট্যাব বার (Home, Goals, **Train**, Targets, Stats, Profile); Train hub (আজকের রুটিন, সাপ্তাহিক স্ট্রিপ + দিনে রুটিন বসানো, রুটিন তালিকা, স্টার্টার প্ল্যান sheet); ব্যায়াম লাইব্রেরি (সার্চ, পেশি/সরঞ্জাম ফিল্টার, ফেভারিট, ৬০টি পর্যন্ত সারি); ব্যায়াম ডিটেইল (পরবর্তী টার্গেট, নিজের সংখ্যা, সাম্প্রতিক সেশন, ফেভারিট); রুটিন এডিটর sheet (নাম, ব্যায়াম যোগ/মুছা/সেট ±, কোন কোন দিন, সেভ/ডিলিট) — "Add exercise" লাইব্রেরি খুলে পিকার হিসেবে কাজ করে ও ড্রাফটে ফেরে। সেভ করা `train` ডেটা `state.json`-এ যায়।
- ধাপ ১ (পরীক্ষিত: `tools/core_test.sh` **73/73 পাস** = আগের 29 + নতুন 44; `cargo check -p lazboring` পাস): core-এ catalog/workout/onerm/plates/progression + `State.train` (`#[serde(default)]`, পুরনো সেভ লোডের টেস্টসহ)। UI অপরিবর্তিত।
- ধাপ ০: দুই প্রজেক্ট পড়া, OpenGym পুনর্গঠন (9667 ফাইল), core টেস্ট চালু (29/29 পাস — `tools/core_test.sh`), পরিকল্পনা (নিচে)।

## ফিচার ম্যাপ — OpenGym → Lazboring (সিদ্ধান্ত)
OpenGym একটি সেলফ-হোস্টেড ওয়েব/Capacitor অ্যাপ। Lazboring অফলাইন নেটিভ। তাই **শুধু ডিভাইস-লোকাল ট্রেনিং ফিচার** আনা হচ্ছে; সার্ভার/অ্যাকাউন্ট/sync ফিচার আনা হবে না।

**আনা হবে (নতুন "Train" ট্যাব + বিদ্যমান স্ক্রিনে সংযোগ):**
1. ব্যায়াম লাইব্রেরি (৬৫৫৪টি: নাম, পেশি, সরঞ্জাম, নির্দেশনা; সার্চ + পেশি/সরঞ্জাম ফিল্টার; ফেভারিট)
2. রুটিন/প্ল্যান: সপ্তাহের প্রতি দিনে রুটিন, ৪টি স্টার্টার প্ল্যান (PPL, Upper/Lower, Full Body, 5×5)
3. গাইডেড ওয়ার্কআউট: সেট/রেপ/ওজন, আগের বারের ওজন প্রি-ফিল, রেস্ট টাইমার, ওয়ার্ম-আপ সেট, সুপারসেট/টাইমড সেট, RIR/RPE
4. প্রোগ্রেশন: linear, double progression, deload (ব্যাখ্যাসহ পরবর্তী টার্গেট)
5. PR ডিটেকশন, estimated 1RM (Epley ডিফল্ট + অন্য সূত্র), ভলিউম
6. প্লেট ক্যালকুলেটর (বার + প্লেটের মালিকানা), 1RM/শতাংশ ক্যালকুলেটর
7. হিস্টরি (এডিট/মুছা/পুরনো ওয়ার্কআউট লগ), অ্যাক্টিভিটি হিটম্যাপ
8. বডি মডিউল: বডিওয়েট লগ + গোল লাইন + চার্ট, মাপ (measurements), BMI
9. Stats: পেশি-ভিত্তিক ভলিউম/রিকভারি, লিফট-ভিত্তিক 1RM কার্ভ, স্ট্রেংথ লেভেল (পরের ধাপ)
10. মডিউল সুইচ (Settings → Modules): Effort, Plates, Body — কিছু মুছে না, শুধু লুকায়
11. **Lazboring-এর সাথে সংযোগ (সবচেয়ে গুরুত্বপূর্ণ):** ওয়ার্কআউট শেষ হলে দৈনিক রুল "Workout 30 minutes" অটো টিক; Home-এ "Today's workout" কার্ড; Reminders-এ ওয়ার্কআউট রিমাইন্ডার; Profile/Share ও export-এ ওয়ার্কআউট ডেটা

**আনা হবে না (কারণসহ):** সার্ভার/passkey/OIDC/sync/admin (Guest-only, INTERNET নেই), AI Coach ও MCP (নেটওয়ার্ক লাগে), Apple Watch/Wear/Garmin/Zepp, Health Connect, widgets (পরে আলাদা অনুরোধে), ২৭ ভাষা (অ্যাপ এখন ইংরেজি), ব্যায়ামের mp4/webp মিডিয়া (zip-এ ছিল না; Slint-এ ভিডিও নেই)।

**UI সিদ্ধান্ত:** Lazboring-এর carbon+ember থিম, `Card/Btn/Seg/Chip/Stepper/Head/Ring` কম্পোনেন্ট পুনর্ব্যবহার; OpenGym-এর লাইম থিম/লেআউট ব্যবহার হবে না। নতুন **"Train" ট্যাব** (Home, Goals, **Train**, Targets, Stats, Profile — ৬টি, লেবেল ১০px)। কোনো পুরনো ট্যাব সরানো হচ্ছে না।

## ধাপ ১-এর সিদ্ধান্ত ও সীমাবদ্ধতা (ধাপ ২+ এর জন্য জরুরি)
- **ক্যাটালগ এখন শুধু ৫৩টি স্টার্টার ব্যায়াম** (`data/exercises.tsv`, আমার লেখা)। ৬৫৫৪টি পেতে PART ফাইল/OpenGym সোর্স আবার দিতে হবে → `reconstruct_opengym.py` → `python3 tools/build_catalog.py <out_dir>`। `build_catalog.py` আসল ফাইলে **পরীক্ষিত নয়** (শুধু বানানো JSON-এ)। ব্যায়ামের নির্দেশনা কলামে নেই — পরে আলাদা ডেটা লাগবে।
- স্টার্টার প্ল্যান ব্যায়াম খোঁজে **নামে** (case-insensitive)। নাম না মিললে `add_plan` false দেয় ও কিছু বদলায় না; টেস্ট `every_starter_plan_resolves_against_the_catalogue` ধরবে।
- সব ওজন **kg-তে সংরক্ষিত**; `Unit` শুধু দেখানোর রূপান্তর। প্লেট সেটআপ নিজের ইউনিটে।
- সপ্তাহের দিন `Date::weekday()` অনুযায়ী (0 = রবিবার); `WorkoutState.week[d]` = রুটিন id, 0 = বিশ্রাম।
- `WorkoutState.active` চলমান ওয়ার্কআউট ধরে রাখে (ধাপ ৩); `finish(session)` সেভ করে `active` খালি করে।
- PR: প্রথমবার করা ব্যায়াম বেসলাইন, PR নয়। ধরন: Weight, OneRm, SetVolume। শুধু আগের তারিখের সেশনের সাথে তুলনা।
- প্রোগ্রেশন: Double ও Linear; টানা ৩ বার ব্যর্থ হলে ১০% deload; `deload_weight()` ম্যানুয়াল বোতামের জন্য।
- **ধাপ ২-এর সিদ্ধান্ত/সীমা:** (Today কার্ডে Start/Resume ধাপ ৩-এ যোগ হয়েছে।) `lib-query` Slint `changed` কলব্যাক দিয়ে সার্চ চালায়; `on_act` এখন `try_borrow_mut` — controller ব্যস্ত থাকলে ওই একটি কলব্যাক বাদ যায় (ইচ্ছাকৃত, RefCell প্যানিক এড়াতে)। কোনো Rust টেস্ট নেই controller-এর জন্য; যাচাই হয়েছে `shot.rs` স্ক্রিনশটে। সপ্তাহ-স্ট্রিপের অক্ষর রবিবার থেকে (S M T W T F S), `Date::weekday()`-এর সাথে মিল রেখে। Sheet-bg সামান্য স্বচ্ছ (আগে থেকেই), তাই নির্বাচিত সারির ব্যাকগ্রাউন্ড অস্বচ্ছ রাখা হয়েছে। Android টার্গেটে কম্পাইল/ফোনে পরীক্ষা হয়নি।
- **অমিল সংশোধন:** `icons.slint`-এ `out` ও `sliders` ছিল কিন্তু `tools/gen_icons.py`-তে ছিল না (হাতে এডিট হয়েছিল); ধাপ ২-এ জেনারেটরে যোগ করা হয়েছে, এখন জেনারেটর চালানো নিরাপদ। নতুন আইকন: dumbbell, star, search, lib।

## বাকি (ক্রমানুসারে)
- [x] ধাপ ১: core — ক্যাটালগ, workout, onerm, plates, progression, `State.train`, টেস্ট
- [x] ধাপ ২: Train ট্যাব (hub: আজকের সেশন, সপ্তাহ-স্ট্রিপ, রুটিন তালিকা) + ব্যায়াম লাইব্রেরি স্ক্রিন + ডিটেইল + রুটিন এডিটর sheet + আইকন (gen_icons.py)
- [x] ধাপ ৩: অ্যাক্টিভ ওয়ার্কআউট স্ক্রিন (সেট টেবিল, স্টেপার, রেস্ট টাইমার, PR টোস্ট, ফিনিশ সামারি)
- [x] ধাপ ৪: হিস্টরি + Body (ওজন চার্ট/গোল/মাপ) + প্লেট/1RM ক্যালকুলেটর sheet + ইউনিট/প্লেট সেটআপ
- [x] ধাপ ৫: Stats ইন্টিগ্রেশন (ভলিউম, 1RM কার্ভ, পেশি মানচিত্র), Modules সুইচ, Home কার্ড, রুল অটো-টিক, রিমাইন্ডার, export
- [ ] ধাপ ৬: পরিষ্কার, README/HANDOFF সংক্ষিপ্ত, শেষ zip

## সিদ্ধান্ত ও সতর্কতা
- চলমান ফিচার (Home/Goals/Targets/Stats/Profile/Settings/Reminders/Login) মুছবে না; নতুন State ফিল্ড অবশ্যই `#[serde(default)]` — পুরনো সেভ ফাইল ভাঙা যাবে না।
- icons.slint হাতে এডিট নয় — `tools/gen_icons.py` বদলিয়ে চালাও।
- Splash/launch রঙ ইচ্ছা করেই ব্র্যান্ড নেভি #101820।
- Guest ডেটা `no_backup` ফোল্ডারে; কোনো ডেটা বাইরে যায় না; INTERNET পারমিশন যোগ করা যাবে না।
- এই পরিবেশে Android build/ফোনে পরীক্ষা সম্ভব নয়: ডেস্কটপ টার্গেটে `cargo check` ও হেডলেস স্ক্রিনশট যাচাই হয়েছে, Android টার্গেট ও আসল ফোন যাচাই হয়নি।
- CI প্রতিবার নতুন signing key বানায়।

## ধাপ ৫-এর সিদ্ধান্ত ও সীমা
- Modules: Effort বন্ধ করলে ওয়ার্কআউট স্ক্রিনের RIR কলাম (হেডারসহ) লুকায়, পুরনো RIR ডেটা থাকে। Plate calculator/Body বন্ধ করলে Train-এর টুল সারি থেকে ওই টাইল লুকায় (স্ক্রিন নিজে মোছা হয় না)।
- রুল অটো-টিক: ওয়ার্কআউট শেষ হলে নামে `workout` থাকা প্রথম অ-টিক রুল টিক হয়; নামের প্রথম সংখ্যা ন্যূনতম মিনিট (Workout 30 minutes → ৩০ মিনিট), সংখ্যা না থাকলে যেকোনো সময়। সময় না মাপা সেশন (`secs == 0`) কিছু টিক করে না। টিক হলে টোস্ট দেখায়; আনটিক করা হাতে করতে হয়। **নোট:** `State::default()`-এ এই রুল আগে থেকেই `d: true`; অনবোর্ডিং রুল রিসেট করে কি না সে পথ আলাদা করে যাচাই করা হয়নি।
- ওয়ার্কআউট রিমাইন্ডার: নাম `workout` দিয়ে শুরু হওয়া রিমাইন্ডার ওই দিন ট্রেন করা হয়ে গেলে, অথবা সাপ্তাহিক প্ল্যান থাকলে বিশ্রামের দিনে, বাজে না (`WorkoutState::reminder_due`)। Settings → Workout reminder রিমাইন্ডার sheet-কে "Workout" নাম বসিয়ে খোলে; সময় sheet-এই বাছতে হয়।
- Export: `Export data` (JSON) এখন `train` (সেশন, বডি, রুটিন, সেটিংস) সহ; `Export workouts (CSV)` শুধু সেট তালিকা (date,workout,exercise,set,type,weight,unit,reps,rir) ক্লিপবোর্ডে কপি করে। ফাইল সেভ নেই (INTERNET/স্টোরেজ পারমিশন লাগে না)। import নেই।
- Stats: 1RM কার্ভ শেষ ৩০ বিন্দু, সেরা লিফট তালিকা ৮টি, পেশি ১০টি (লক্ষ্য-পেশি = ক্যাটালগের `target`)। "রিকভারি" মানে শুধু কত দিন আগে শেষ ট্রেন হয়েছে; কোনো রিকভারি-স্কোর নেই।
- `AppState.shot-scroll` শুধু `shot.rs` স্ক্রিনশটের স্ক্রল-হুক (Home ও Settings), অ্যাপের আচরণে প্রভাব নেই।
- যাচাই: core 96/96, `cargo check -p lazboring` পাস (সতর্কতা নেই), স্ক্রিনশটে চোখে দেখা: Training stats, Stats কার্ড, Home কার্ড, RIR ছাড়া ওয়ার্কআউট, Settings Training/Data সারি, রিমাইন্ডার sheet। **দেখা হয়নি:** দীর্ঘ (≥৩০ মিনিট) আসল ওয়ার্কআউটে অটো-টিক (হেডলেস শটে সময় ~০; লজিক শুধু `engine` টেস্টে), আসল ফোনে রিমাইন্ডার নোটিফিকেশন, ক্লিপবোর্ড কপি।
- `shot.rs` এখন যেকোনো সপ্তাহের দিনে চলে (বিশ্রামের দিনে প্রথম রুটিন ব্যবহার করে); আগে শুধু রুটিনের দিনে চলত।

## ধাপ ৪-এর সিদ্ধান্ত ও সীমা
- History: শেষ ১২ সপ্তাহের হিটম্যাপ (রবিবার-শুরু, ডানে নতুন সপ্তাহ; ঘরের গাঢ়ত্ব = ওই দিনের কাজের সেট), তালিকা প্রথমে ৪০টি (`LIST_CAP`) তারপর Show all। সেশন ডিটেইল এডিটরে তারিখ ±১ দিন, ওজন/রেপ ±, সেট মুছা (শেষ সেট মুছলে ব্যায়াম, শেষ ব্যায়াম মুছলে সেশন মুছে যায়), পুরো সেশন মুছা (নিশ্চিতকরণ sheet)। + বোতামে পুরনো ওয়ার্কআউট লগ: তারিখ (ডিফল্ট গতকাল) + রুটিন বেছে নিলে ওয়ার্ম-আপ ছাড়া সব সেট টিক করা অবস্থায় সেভ হয়, তারপর এডিটরে সংখ্যা ঠিক করতে হয়। সময়ের তথ্য (`secs`, `t0`) 0।
- Body: ওজন দিনে একটাই এন্ট্রি (আজকের), মাপ (chest/waist/hips/arm/thigh/neck) সবসময় cm, একই দিনের এন্ট্রিতে ওজনের সাথে থাকে। চার্ট রেঞ্জ 30 দিন/90 দিন/সব, গোল লাইন, চার্টে ট্যাপ করে বিন্দু বাছা। BMI-তে `State.h` ব্যবহার, Edit height পুরনো `height` sheet খোলে; BMI লেবেল শুধু মোটামুটি নির্দেশ।
- Plates: লক্ষ্য ওজন বর্তমান ইউনিটে; প্লেট সেটআপ বদলে (বার ±, প্রতিটি প্লেটের সংখ্যা জোড়ায় ±) — নতুন প্লেটের ওজন যোগ করার UI নেই। ইউনিট বদলালে আসল (stock) সেটআপ নতুন ইউনিটের stock-এ বদলায়, কাস্টম হলে ওজনগুলো রূপান্তর হয়ে ০.২৫-এ গোল হয়। 1RM: ওজন/রেপ, ৭ ফর্মুলা, Reps/Percent টেবিল।
- `Modules` ফ্ল্যাগ এখন Settings → Training থেকে বদলানো যায় (ধাপ ৫)।
- Settings → Training সারি কোডে আছে (`controller.rs` `refresh_settings`) ও `set-unit`/`set-plates`/`set-formula` অ্যাকশন আছে, কিন্তু স্ক্রিনশটে ওই সারি ফোল্ডের নিচে ছিল বলে **চোখে দেখা হয়নি**; ইউনিট-বদলের লজিক core টেস্টে যাচাই, UI-তে নয়।
- controller-এর জন্য এখনো Rust টেস্ট নেই; যাচাই `shot.rs` স্ক্রিনশটে (পরীক্ষিত: core `core_test.sh` 89/89, `cargo check -p lazboring` পাস, History/Session/Body/Plates/1RM স্ক্রিন ও sheet চোখে দেখা)।

## ধাপ ৩-এর সীমা
- রেস্ট টাইমার `rest_end` (unix সেকেন্ড) শুধু মেমোরিতে — অ্যাপ বন্ধ হলে রেস্ট হারায়, ওয়ার্কআউট হারায় না।
- ওয়ার্কআউটের ভেতরে ব্যায়াম যোগ/ক্রম বদল নেই; এডিটরে `warmup`/সুপারসেট `group` সেট করার UI নেই (ডেটা ও লজিক আছে)।
- ইউনিট lb হলে ওজন-ধাপ ৫ lb, kg হলে `WorkoutState.step`; ইউনিট বদলানো যায় Settings → Training → Units থেকে (ধাপ ৪)।
- সময় `SystemTime` থেকে; ডিভাইসের ঘড়ি বদলালে সময় ভুল দেখাতে পারে। "Workout 30 minutes" রুল অটো-টিক ধাপ ৫-এ হয়েছে।

## পরবর্তী প্রম্পট
"HANDOFF.md পড়ো। ধাপ ০-৫ শেষ। এখন **ধাপ ৬** করো: কোড পরিষ্কার (অব্যবহৃত কোড/সতর্কতা, `login.slint` deprecated `viewport-height` → `content-height`), README ও HANDOFF সংক্ষিপ্ত ও আপ-টু-ডেট করা (ধাপ-ভিত্তিক ইতিহাস ছোট করো, কিন্তু সীমা/সিদ্ধান্ত রাখো), controller-এর যুক্তিযোগ্য অংশ core-এ সরিয়ে টেস্ট বাড়ানো, `tools/core_test.sh` + `cargo check -p lazboring` + `examples/shot.rs` চালানো, শেষ `Lazboring-final.zip` দাও। নতুন ফিচার যোগ করবে না, পুরনো ফিচার নষ্ট করবে না।"

## ইতিহাস
- আপডেট ১–২: অ্যাপের নাম Lazboring করা; নেটিভ Slint লগইন (শুধু Guest, ডেটা ফোনে)।
- আপডেট ৩: docs/prototype-র সব মেনু হুবহু নেটিভে (Home, Goals/Explore, Targets, Stats, Profile, Detail, Settings, Reminders, sheets); পুরনো সবুজ রঙ ও অব্যবহৃত state সরানো। জানা বাকি: Detail শুধু featured challenge দেখায়; sheet drag-to-dismiss নেই।
- ধাপ ০ (এই অনুরোধ): পরিকল্পনা।
- ধাপ ১: core-এ ব্যায়াম ক্যাটালগ (স্টার্টার ৫৩টি), workout মডেল, 1RM (৭ সূত্র), প্লেট ক্যালকুলেটর, প্রোগ্রেশন, PR, `State.train`; ৭৩ টেস্ট পাস। HANDOFF সংশোধন: reconstruct স্ক্রিপ্ট আগে থেকেই ছিল; পারমিশন তালিকা ও লগইন-আচরণ স্পষ্ট করা; `cargo check` এখন চলে; PART ফাইল zip-এ নেই।
- ধাপ ২: Train ট্যাব (hub, লাইব্রেরি, ডিটেইল, রুটিন এডিটর, স্টার্টার প্ল্যান, সাপ্তাহিক সূচি); জেনারেটর/icons.slint অমিল ঠিক; ক্যাটালগ এখনো ৫৩টি।
- ধাপ ৩: অ্যাক্টিভ ওয়ার্কআউট (সেট লগ, রেস্ট টাইমার, লাইভ PR, ফিনিশ সামারি, ডিসকার্ড, রিজিউম); core-এ `start_session`, `set_pr`।
- ধাপ ৪: হিস্টরি (হিটম্যাপ, সেশন এডিটর, পুরনো ওয়ার্কআউট লগ), Body (ওজন চার্ট/গোল/মাপ/BMI), প্লেট ও 1RM ক্যালকুলেটর, ইউনিট kg/lb ও প্লেট সেটআপ UI; core টেস্ট ৮৯। HANDOFF সংশোধন: cargo check অ-যাচাইকৃত দাবি ভুল ছিল (ডেস্কটপে পাস), ধাপ ২-এর Start বোতাম নেই কথাটা পুরনো ছিল, README-র স্ক্রিন তালিকা (welcome → login) ঠিক।
- ধাপ ৫: Training stats স্ক্রিন (সাপ্তাহিক ভলিউম, সেরা লিফট ও 1RM কার্ভ, পেশি-সেট), Stats ও Home কার্ড, Modules সুইচ (Effort/Plates/Body), Workout রুল অটো-টিক, ওয়ার্কআউট রিমাইন্ডার (ট্রেন করা হলে/বিশ্রামের দিনে নীরব), export-এ train ডেটা ও CSV; core টেস্ট ৯৬। `shot.rs` সপ্তাহের দিন-নিরপেক্ষ হলো।
