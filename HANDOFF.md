# HANDOFF — Lazboring (OpenGym ফিচার ইন্টিগ্রেশন)

> অবস্থা: **ধাপ ৩ সম্পন্ন (অ্যাক্টিভ ওয়ার্কআউট)**। পরের কাজ **ধাপ ৪ (হিস্টরি + Body + ক্যালকুলেটর)**।

## প্রজেক্ট
- **অ্যাপ:** Lazboring — Rust + Slint নেটিভ Android ডিসিপ্লিন ট্র্যাকার (WebView নেই), শুধু Guest/অফলাইন, INTERNET পারমিশন নেই (আছে: VIBRATE, POST_NOTIFICATIONS, ACCESS_FINE_LOCATION, ACTIVITY_RECOGNITION)। লগইন স্ক্রিনে email/Google ফর্ম আছে কিন্তু শুধু যাচাই করে টোস্ট দেখায়; কাজ করে কেবল Guest।
- **গুরুত্বপূর্ণ ফাইল:**
  - `crates/core/src/{model,engine,storage,clock,format,sensors,auth}.rs` — UI-মুক্ত লজিক + টেস্ট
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
  - পুরো কম্পাইল-চেক: `cargo check -p lazboring` (ডেস্কটপ টার্গেট) — Rust 1.97 + Cargo.lock v4 পরিবেশে ধাপ ১-এ **পাস করেছে** (Slint UI সহ)। পুরনো rustc-তে এটা চলে না।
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
- **ধাপ ২-এর সিদ্ধান্ত/সীমা:** Today কার্ডে এখনো "Start workout" বোতাম নেই (ধাপ ৩-এ যোগ হবে; এখন "View routine")। `lib-query` Slint `changed` কলব্যাক দিয়ে সার্চ চালায়; `on_act` এখন `try_borrow_mut` — controller ব্যস্ত থাকলে ওই একটি কলব্যাক বাদ যায় (ইচ্ছাকৃত, RefCell প্যানিক এড়াতে)। কোনো Rust টেস্ট নেই controller-এর জন্য; যাচাই হয়েছে `shot.rs` স্ক্রিনশটে। সপ্তাহ-স্ট্রিপের অক্ষর রবিবার থেকে (S M T W T F S), `Date::weekday()`-এর সাথে মিল রেখে। Sheet-bg সামান্য স্বচ্ছ (আগে থেকেই), তাই নির্বাচিত সারির ব্যাকগ্রাউন্ড অস্বচ্ছ রাখা হয়েছে। Android টার্গেটে কম্পাইল/ফোনে পরীক্ষা হয়নি।
- **অমিল সংশোধন:** `icons.slint`-এ `out` ও `sliders` ছিল কিন্তু `tools/gen_icons.py`-তে ছিল না (হাতে এডিট হয়েছিল); ধাপ ২-এ জেনারেটরে যোগ করা হয়েছে, এখন জেনারেটর চালানো নিরাপদ। নতুন আইকন: dumbbell, star, search, lib।

## বাকি (ক্রমানুসারে)
- [x] ধাপ ১: core — ক্যাটালগ, workout, onerm, plates, progression, `State.train`, টেস্ট
- [x] ধাপ ২: Train ট্যাব (hub: আজকের সেশন, সপ্তাহ-স্ট্রিপ, রুটিন তালিকা) + ব্যায়াম লাইব্রেরি স্ক্রিন + ডিটেইল + রুটিন এডিটর sheet + আইকন (gen_icons.py)
- [x] ধাপ ৩: অ্যাক্টিভ ওয়ার্কআউট স্ক্রিন (সেট টেবিল, স্টেপার, রেস্ট টাইমার, PR টোস্ট, ফিনিশ সামারি)
- [ ] ধাপ ৪: হিস্টরি + Body (ওজন চার্ট/গোল/মাপ) + প্লেট/1RM ক্যালকুলেটর sheet
- [ ] ধাপ ৫: Stats ইন্টিগ্রেশন (ভলিউম, 1RM কার্ভ, পেশি মানচিত্র), Modules সুইচ, Home কার্ড, রুল অটো-টিক, রিমাইন্ডার, export
- [ ] ধাপ ৬: পরিষ্কার, README/HANDOFF সংক্ষিপ্ত, শেষ zip

## সিদ্ধান্ত ও সতর্কতা
- চলমান ফিচার (Home/Goals/Targets/Stats/Profile/Settings/Reminders/Login) মুছবে না; নতুন State ফিল্ড অবশ্যই `#[serde(default)]` — পুরনো সেভ ফাইল ভাঙা যাবে না।
- icons.slint হাতে এডিট নয় — `tools/gen_icons.py` বদলিয়ে চালাও।
- Splash/launch রঙ ইচ্ছা করেই ব্র্যান্ড নেভি #101820।
- Guest ডেটা `no_backup` ফোল্ডারে; কোনো ডেটা বাইরে যায় না; INTERNET পারমিশন যোগ করা যাবে না।
- এই পরিবেশে Android build/ফোনে পরীক্ষা সম্ভব নয়; `app` ক্রেটের Rust কম্পাইল যাচাই হয়নি (পুরনো ধাপগুলোর `cargo check`-ও বাকি)।
- CI প্রতিবার নতুন signing key বানায়।

## ধাপ ৩-এর সীমা
- রেস্ট টাইমার `rest_end` (unix সেকেন্ড) শুধু মেমোরিতে — অ্যাপ বন্ধ হলে রেস্ট হারায়, ওয়ার্কআউট হারায় না।
- ওয়ার্কআউটের ভেতরে ব্যায়াম যোগ/ক্রম বদল নেই; এডিটরে `warmup`/সুপারসেট `group` সেট করার UI নেই (ডেটা ও লজিক আছে)।
- ইউনিট lb হলে ওজন-ধাপ ৫ lb, kg হলে `WorkoutState.step`; ইউনিট বদলানোর UI এখনো নেই।
- সময় `SystemTime` থেকে; ডিভাইসের ঘড়ি বদলালে সময় ভুল দেখাতে পারে। "Workout 30 minutes" রুল অটো-টিক ধাপ ৫-এ।

## পরবর্তী প্রম্পট
"HANDOFF.md পড়ো। ধাপ ০-৩ শেষ। এখন **ধাপ ৪** করো: (ক) হিস্টরি স্ক্রিন (Train hub থেকে; সেশন তালিকা, সেশন ডিটেইল, এডিট/মুছা `delete_session`/`finish` দিয়ে, পুরনো ওয়ার্কআউট হাতে লগ), অ্যাক্টিভিটি হিটম্যাপ (`trained_on`); (খ) Body স্ক্রিন: বডিওয়েট লগ `log_body`, গোল লাইনসহ চার্ট, মাপ (cm), BMI (`workout::bmi`, উচ্চতা `State.h`); (গ) প্লেট ক্যালকুলেটর ও 1RM/শতাংশ ক্যালকুলেটর sheet (`plates::load`, `onerm::rep_table`, ফর্মুলা বাছাই `WorkoutState.formula`); (ঘ) ইউনিট kg/lb ও প্লেট সেটআপ বদলের UI। Lazboring থিম/কম্পোনেন্ট; অ্যাকশন `controller/` এর নতুন ফাইলে। প্রতি ধাপে `tools/core_test.sh`, `cargo check -p lazboring`, `examples/shot.rs` স্ক্রিনশট। পুরনো ফিচার মুছবে না। শেষে HANDOFF আপডেট ও Lazboring-step4.zip দাও।"

## ইতিহাস
- আপডেট ১–২: অ্যাপের নাম Lazboring করা; নেটিভ Slint লগইন (শুধু Guest, ডেটা ফোনে)।
- আপডেট ৩: docs/prototype-র সব মেনু হুবহু নেটিভে (Home, Goals/Explore, Targets, Stats, Profile, Detail, Settings, Reminders, sheets); পুরনো সবুজ রঙ ও অব্যবহৃত state সরানো। জানা বাকি: Detail শুধু featured challenge দেখায়; sheet drag-to-dismiss নেই।
- ধাপ ০ (এই অনুরোধ): পরিকল্পনা।
- ধাপ ১: core-এ ব্যায়াম ক্যাটালগ (স্টার্টার ৫৩টি), workout মডেল, 1RM (৭ সূত্র), প্লেট ক্যালকুলেটর, প্রোগ্রেশন, PR, `State.train`; ৭৩ টেস্ট পাস। HANDOFF সংশোধন: reconstruct স্ক্রিপ্ট আগে থেকেই ছিল; পারমিশন তালিকা ও লগইন-আচরণ স্পষ্ট করা; `cargo check` এখন চলে; PART ফাইল zip-এ নেই।
- ধাপ ২: Train ট্যাব (hub, লাইব্রেরি, ডিটেইল, রুটিন এডিটর, স্টার্টার প্ল্যান, সাপ্তাহিক সূচি); জেনারেটর/icons.slint অমিল ঠিক; ক্যাটালগ এখনো ৫৩টি।
- ধাপ ৩: অ্যাক্টিভ ওয়ার্কআউট (সেট লগ, রেস্ট টাইমার, লাইভ PR, ফিনিশ সামারি, ডিসকার্ড, রিজিউম); core-এ `start_session`, `set_pr`।
