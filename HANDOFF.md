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

## চেকলিস্ট (আপডেট ২)
- [x] ধাপ ১: নাম বদল
- [x] ধাপ ২: লগইন UI (login.slint)
- [x] ধাপ ৩: validation, password meter, Guest login; data ফোনেই
- [ ] ধাপ ৪: ফোনে APK পরীক্ষা
- [ ] পরে: Firebase (Google ও email login)

## শেষ হওয়া কাজ
লগইন পেজ; শুধু Guest চালু। Commitment 7/30/90/Lifetime। 

## ধাপ ৪ (ব্যবহারকারী: "আগের লগইন পেজ টাতো সরাওনি, ওটা সরাও।")
পুরনো সবুজ welcome স্ক্রিন (screens/welcome.slint) মুছে ফেলা হয়েছে। Guest → সরাসরি Home, নির্বাচিত commitment দিয়ে। Abandon করলে লগইনে ফেরে।

## বদলানো ফাইল (ধাপ ২-৩)
ui/screens/login.slint ও ui/images/ (নতুন), ui/main.slint, ui/state.slint, ui/screens/welcome.slint, src/controller.rs, src/platform/android.rs, examples/shot.rs, core/src/auth.rs (নতুন), core/src/lib.rs, core/src/storage.rs

## যাচাই
core test 28টি পাস; desktop-এ login/signup/guest স্ক্রিনশট দেখা হয়েছে। Android compile/ফোনে পরীক্ষা হয়নি (platform/android.rs বদলেছে)।

## জানা সমস্যা
- ব্যাকগ্রাউন্ড ভিডিওর বদলে তার স্থির ছবি। Inter ফন্ট ও ছোট কিছু অ্যানিমেশন নেই।
- Keep me logged in এখনো কিছু করে না (Guest সবসময় মনে থাকে)। Terms/Privacy পেজ নেই। Log out বাটন নেই।
- আগে থেকে challenge থাকলে Guest login সেটাই খোলে, নতুন commitment নেয় না।
- অ্যাপে INTERNET permission নেই; Firebase যোগ করলে লাগবে।
- CI প্রতিবার নতুন signing key বানায় (Google login-এর SHA-1-এর জন্য স্থায়ী key লাগবে)।

## পরবর্তী প্রম্পট
"HANDOFF.md পড়ো। আমি build log/ফোনের স্ক্রিনশট দিচ্ছি। শুধু সেই সমস্যা ঠিক করো। Firebase চাইলে আগে স্থায়ী signing key, তারপর google-services সেটআপ করো। HANDOFF আপডেট করে Lazboring-Android-v9.zip দাও।"
