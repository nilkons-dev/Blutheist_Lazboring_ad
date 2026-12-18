# HANDOFF — Lazboring Android

## লক্ষ্য (ব্যবহারকারীর নিজের ভাষায়)
> [এবার আমি অ্যাপ্লিকেশনের টারমার্কসের মাধ্যমে GitHub এ পুশ করতে চাই। তাই আমাকে এরকম কমান্ড তৈরি করে দাও। সিঙ্গেল কমান্ড দিবা ঠিক এরকম।
> rm -rf ~/lz_tmp; unzip -oq ~/storage/downloads/Lazboring-Android-v4.zip -d ~/lz_tmp && if test ! -d ~/Blutheist_Lazboring_ad/.git; then git clone https://github.com/nilkons-dev/Blutheist_Lazboring_ad.git ~/Blutheist_Lazboring_ad; fi; cd ~/Blutheist_Lazboring_ad && git config user.name "nilkons-dev" && git config user.email "ankan6610@gmail.com" && git checkout -B main && cp -a ~/lz_tmp/. . && git add -A && git commit -m "Rename to Lazboring, update workflow actions, fix repeated welcome screen"; git push -u origin main]

নিয়ম:
1. কোড বদলানোর আগে HANDOFF.md বানাও: আমার চাওয়া (হুবহু আমার ভাষায়) আর ছোট ছোট ধাপের চেকলিস্ট। পুরো প্রজেক্টসহ zip করে আমাকে দাও।
2. একবারে একটি ধাপ করো। প্রতি ধাপ শেষে HANDOFF.md আপডেট করে নতুন zip দাও (project-step1.zip, project-step2.zip...)।
3. HANDOFF.md-এ থাকবে: লক্ষ্য, শেষ হওয়া কাজ, বাকি কাজ, বদলানো ফাইল, জানা সমস্যা, এবং "পরবর্তী প্রম্পট" অংশ, যেখানে পরের Claude-এর জন্য স্পষ্ট নির্দেশ তুমি নিজে লিখবে।
4. ব্যাখ্যা ছোট রাখো, লিমিট বাঁচাও।

### নতুন অনুরোধ (আপডেট ২, হুবহু)
> নতুন একটি আপডেট করতে চাই। প্রথমত আ আমার অ্যাপ্লিকেশনের সোর্স কোডটা ভালো করে খেয়াল করো। সমস্ত জায়গায় অ্যাপ্লিকেশনের পুরনো যে নামটা, সেই নামটা সরিয়ে দিয়ে লেস বোরিং নামটা ব্যবহার করো এবং অ্যাপ্লিকেশনটার লগইন পেজটার এখানে দেওয়া আছে HTML ফাইলটা চেক করো। এই লগইন পেজটাই এড করে দাও। এই লগইন পেজটার কোডটা নেটিভ অ্যান্ড্রয়েড কোডে লিখবা। যে কোড দিয়ে তুমি পুরো সোর্স কোডটি বানিয়েছো, সেই কোড দিয়ে প্রফেশনালভাবে লিখবা এবং লগইন পেজটা এমন হবে আমার অ্যাপ্লিকেশনের। এই HTML ফাইলে যেরকম আছে এটাই হবে।
> আরেকজন প্রফেশনাল ডেভেলপারের মতো কাজ শুরু করো। কাজগুলো ধাপে ধাপে করবা, আগে বুঝবা, পরিকল্পনা করবা, এরপরে ধাপে ধাপে কাজ শেষ করবা। স্মার্টভাবে কাজ করো যেন এক রিকোয়েস্টেই সমস্ত টোকেন শেষ না হয়ে যায়।

### আপডেট ২-এর বাড়তি নির্দেশ (হুবহু)
> আপাতত লগইন পেজে গেস্টের মাধ্যমে লগইন করার অংশটা কাজ করবে এবং গুগল লগইন আমি পরে যুক্ত করব ফায়ারবেস এবং যে মাধ্যমে যুক্ত করতে হয় সেই মাধ্যমে। আপাতত তুমি লগইন পেজটা এমনভাবে তৈরি করো যেন সমস্ত ফাংশনই থাকুক, কিন্তু আপাতত শুধু ইউজাররা লগইন অ্যাজ গেস্ট হিসেবে লগইন করবে এবং গেস্ট হিসেবে লগইন করলে সেখানে কোনো প্রকার ডেটা বাইরে যাবে না, অর্থাৎ ডেটা ফোনেই সেভ থাকবে।

### আপডেট ৩ (হুবহু)
> আপলোড করার যে ফাইলটি ওপেন করো, এর ভিতর আমার অ্যাপ্লিকেশনের ভিতরকার সমস্ত মেনুর ডিজাইন কেমন হবে সেটা দেওয়া আছে। এই সেম ডিজাইনটাই মেইন অ্যাপ্লিকেশনের ভিতর ঢুকিয়ে দাও, পুরনো মেনু বাদ দাও এবং এই মেনুটি ব্যবহার করো। মেনুটি যেরকম দেওয়া আছে হুবহু প্রত্যেকটি মেনু সেম টু সেম একই রকম হতে হবে।

## রেফারেন্স
docs/prototype/ (index.html, app.js, design.css, extra.css, s_*.png)। দেখতে: playwright দিয়ে index.html খুলে `[data-a=guest]` চেপে ট্যাব বদলাও (`[data-a=tab][data-v=goals]`), `#screen` 390x844 স্ক্রিনশট নাও। পুরো app.js পড়ো না; V.<screen> ফাংশন ও sheetHTML শুধু পড়ো।
প্রোটোটাইপের মডেল: একাধিক challenge (Active/Explore), accent রঙ, journal, badges, stats chart, legal sheet। বর্তমান engine-এ একটি challenge; তাই UI-র সাথে core মডেল ধাপে ধাপে বাড়াতে হবে।

## চেকলিস্ট (আপডেট ৩)
- [x] আগের কাজ: নাম বদল, লগইন (শুধু Guest), welcome সরানো
- [x] ধাপ ১: নতুন থিম (carbon + ember accent, 5 accent palette), Card/Btn/Chip/Toggle/Check/Seg/Header/TabBar, glow, Home প্রায় হুবহু (বাকি: "Counting live" সবুজ ডট, ring-এর ভেতরের আইকন, status bar নেই — Android-এ সিস্টেমের)
- [x] ধাপ ২: Goals (Active/Explore, Featured, All active, Start new) ও Targets। Explore catalog প্রোটোটাইপের ৫টি। (বাকি: Goals row ট্যাপ করে সেই challenge-এর Detail খোলা — ধাপ ৪; done টেক্সটে strikethrough Slint-এ নেই, শুধু ধূসর)
- [x] ধাপ ৩: Stats ও Profile (লেআউট হুবহু; badges 7/14/30/90; Log out এখন ডেটা না মুছে শুধু লগইনে ফেরে। বাকি: Insights-এর "Best day / Hardest rule / Avg steps / Rules done" এখনো পুরনো চার তথ্য; chart-এর বাঁ লেবেল "N days ago", প্রোটোটাইপে তারিখ; Stats-এর Week/Month ডেটা আছে কিনা ফোনে দেখতে হবে)
- [x] ধাপ ৪: Detail (milestones-এ next হাইলাইট), Settings (গ্রুপ, accent dot, reset লাল), Reminders। সময় এখন "6:30 AM" ফরম্যাটে। (বাকি: Goals row ট্যাপে সেই challenge-এর Detail খোলা — Detail এখনো শুধু featured দেখায়; Settings-এ "Prototype tools" ইচ্ছা করেই বাদ)
- [x] ধাপ ৫: Sheets — নতুন: goal (step goal stepper), accent (৫ swatch, ট্যাপে প্রয়োগ), length (14/30/60, নতুন challenge-এর ডিফল্ট, `State.dl`), reset (confirm); পুনর্লিখিত: height (Stepper + cm), challenge/target/reminder/journal (NAME/CATEGORY/TIME/MOOD/NOTES লেবেল, "Starts at"/"Remind at", ডিফল্ট সময় 6:30 AM/9:30 PM), abandon (লাল warn panel), share (LAZBORING + accent glow), win/fail (milestone: আইকন-বৃত্ত), legal ("Got it"), profile শিরোনাম "Your name"। Settings-এর accent/length/goal/reset সারি এবং Home-এর step goal এখন sheet খোলে (আগে cycle করত)। (বাকি: sheet drag-to-dismiss নেই; Target category এখনো Health/Work/Study/Personal ও mood Great/Good/Okay/Low — core মডেলের কারণে, প্রোটোটাইপে Fitness/Work/Personal ও Focused…; হুবহু করতে হলে core বদলাতে হবে)
- [x] ধাপ ৬: পুরনো সবুজ রঙ (sheets.slint-এর #6b746f/#2a342f, controller-এর ফলব্যাক 0x3DCB7A → ember) সরানো; অব্যবহৃত state prop (f-name, plan-index, welcome-initial, plan-hint, start-label, ticks-*, map-title, share-name), Rust setter ও `ticks()`, `Hex` কম্পোনেন্ট, `cycle_step_goal`, `STEP_GOALS` মুছে ফেলা। Android কনফিগ দেখা হয়েছে (package dev.nilkons.lazboring, minSdk 26, পারমিশন VIBRATE/NOTIFICATIONS/LOCATION/ACTIVITY_RECOGNITION, INTERNET নেই — Guest-only তাই ঠিক)। Splash ও launch রঙ ইচ্ছা করেই ব্র্যান্ড নেভি #101820 (থিমের অংশ নয়)। যাচাই: main.slint কম্পাইল OK। বাকি: cargo check/test ও ফোনে পরীক্ষা এখনো হয়নি।

## ধাপ ৬ — বদলানো ফাইল
core/model.rs, core/engine.rs, app/ui/{state,sheets,components}.slint, src/controller.rs (শুধু মুছে ফেলা/পরিষ্কার)।

## ধাপ ৫ — বদলানো ফাইল
core/model.rs (`dl`), core/engine.rs (`set_step_goal`, `default_len`, টেস্ট), app/ui/sheets.slint, state.slint, main.slint (SwatchItem export), screens/home.slint, src/controller.rs।

## ধাপ ১ নোট
- Goals/Targets/Stats/Profile/Detail/Settings/Reminders এখন নতুন রঙ পেয়েছে কিন্তু লেআউট পুরনো (এগুলো ধাপ ২-৪)।
- Goals-এর Featured কার্ড এখনো সবুজ রঙ হার্ডকোড (challenges.slint) — ধাপ ২-তে ঠিক হবে।
- ACCENTS এখন ৫টি (Ember ডিফল্ট); Accent sheet ধাপ ৫-এ প্রোটোটাইপের মতো হবে।

## জানা সমস্যা
- ধাপ ৫: এই পরিবেশে cargo নেই, তাই Rust কম্পাইল/টেস্ট চালানো যায়নি — শুধু .slint ফাইল slint দিয়ে কম্পাইল-চেক করা হয়েছে (main.slint OK)। প্রথমে `cargo check` ও `cargo test -p lazboring-core` চালাও; নতুন টেস্ট: `step_goal_and_default_length_settings`।
- ধাপ ৫-এর sheet স্ক্রিনশট প্রোটোটাইপের সাথে পাশাপাশি মেলানো হয়নি (shot.rs চালানো যায়নি)।
- Android build/ফোনে পরীক্ষা হয়নি; INTERNET permission নেই; Guest ডেটা no_backup ফোল্ডারে।
- CI প্রতিবার নতুন signing key বানায়।

## পরবর্তী প্রম্পট
"HANDOFF.md পড়ো। সব ধাপ শেষ। প্রথমে `cargo check`/`cargo test` চালিয়ে ধাপ ৫-এর কোড যাচাই করো, এরপর shot.rs দিয়ে সব স্ক্রিন ও sheet প্রোটোটাইপের সাথে মেলাও এবং CI-তে APK বানিয়ে ফোনে পরীক্ষা করো। প্রতিটি স্ক্রিন docs/prototype থেকে স্ক্রিনশট নিয়ে 390x844-এ পাশাপাশি মিলিয়ে দেখো। শেষে cargo check, test, HANDOFF আপডেট, আর পরের Lazboring-Android-vN.zip দাও।"
