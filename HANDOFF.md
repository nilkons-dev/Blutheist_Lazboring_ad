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
  - ডেস্কটপ: `cargo run -p lazboring --bin lazboring-desktop`; APK: GitHub Actions `build-android.yml` (প্রতিবার নতুন signing key বানায়)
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
