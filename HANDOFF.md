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

## চেকলিস্ট (আপডেট ২)
- [x] ধাপ ১: Strict90 -> Lazboring (crate, package dev.nilkons.lazboring, Java ফোল্ডার, env, CI, README)
- [ ] ধাপ ২: লগইন UI, নতুন crates/app/ui/screens/login.slint (hero, Sign in/Sign up/Reset, field, light/dark, glass)
- [ ] ধাপ ৩: লগইন logic (validation, password meter, session মনে রাখা, controller.rs, state.slint, main.slint)

## শেষ হওয়া কাজ
- আপডেট ১: Termux পুশ কমান্ড। ধাপ ১ (নাম বদল)।

## বদলানো ফাইল
Strict90 থাকা সব ফাইল (Cargo.toml/lock, src, examples, CI, README), GpsBridge.java সরানো, docs/login-design.html (নতুন, ডিজাইন রেফারেন্স)।

## যাচাই
core test 27টি পাস; desktop `cargo check -p lazboring` পাস। Android build করা হয়নি।

## জানা সমস্যা
- package নাম বদলানোয় নতুন APK আলাদা অ্যাপ হিসেবে ইনস্টল হবে; পুরনো অ্যাপের ডেটা আসবে না।
- CI প্রতিবার নতুন signing key বানায়।
- পুশ কমান্ডের `cp -a` repo থেকে পুরনো ফাইল মোছে না, তাই পুরনো strict90 Java ফোল্ডার মুছতে `git rm` লাগে (কমান্ডে আছে)।
- অ্যাপে কোনো server নেই; আসল অ্যাকাউন্টের জন্য backend (যেমন Firebase) লাগবে। ব্যবহারকারীর সিদ্ধান্ত বাকি।

## পরবর্তী প্রম্পট
"HANDOFF.md পড়ো। শুধু ধাপ ২ করো: docs/login-design.html হুবহু অনুসরণ করে Slint-এ login.slint বানাও (v4 light/dark token ও শেষ CSS override গুলোই চূড়ান্ত; base64 অংশ পড়ো না)। বিদ্যমান theme/components ব্যবহার করো, cargo check ও examples/shot.rs দিয়ে স্ক্রিনশট যাচাই করো, HANDOFF আপডেট করে Lazboring-Android-v7.zip দাও।"
