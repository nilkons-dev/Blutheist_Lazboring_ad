# HANDOFF — Lazboring Android

## লক্ষ্য (ব্যবহারকারীর নিজের ভাষায়)
> [এবার আমি অ্যাপ্লিকেশনের টারমার্কসের মাধ্যমে GitHub এ পুশ করতে চাই। তাই আমাকে এরকম কমান্ড তৈরি করে দাও। সিঙ্গেল কমান্ড দিবা ঠিক এরকম।
> rm -rf ~/lz_tmp; unzip -oq ~/storage/downloads/Lazboring-Android-v4.zip -d ~/lz_tmp && if test ! -d ~/Blutheist_Lazboring_ad/.git; then git clone https://github.com/nilkons-dev/Blutheist_Lazboring_ad.git ~/Blutheist_Lazboring_ad; fi; cd ~/Blutheist_Lazboring_ad && git config user.name "nilkons-dev" && git config user.email "ankan6610@gmail.com" && git checkout -B main && cp -a ~/lz_tmp/. . && git add -A && git commit -m "Rename to Lazboring, update workflow actions, fix repeated welcome screen"; git push -u origin main]

নিয়ম:
1. কোড বদলানোর আগে HANDOFF.md বানাও: আমার চাওয়া (হুবহু আমার ভাষায়) আর ছোট ছোট ধাপের চেকলিস্ট। পুরো প্রজেক্টসহ zip করে আমাকে দাও।
2. একবারে একটি ধাপ করো। প্রতি ধাপ শেষে HANDOFF.md আপডেট করে নতুন zip দাও (project-step1.zip, project-step2.zip...)।
3. HANDOFF.md-এ থাকবে: লক্ষ্য, শেষ হওয়া কাজ, বাকি কাজ, বদলানো ফাইল, জানা সমস্যা, এবং "পরবর্তী প্রম্পট" অংশ, যেখানে পরের Claude-এর জন্য স্পষ্ট নির্দেশ তুমি নিজে লিখবে।
4. ব্যাখ্যা ছোট রাখো, লিমিট বাঁচাও।

## চেকলিস্ট
- [x] ধাপ ১: zip আর GitHub repo মিলিয়ে দেখা, পুশ কমান্ড তৈরি
- [ ] ধাপ ২: ব্যবহারকারী Termux-এ কমান্ড চালাবে
- [ ] ধাপ ৩: GitHub Actions build ফল যাচাই (error হলে ঠিক করা)

## শেষ হওয়া কাজ
নিচের পুশ কমান্ড তৈরি:
```sh
rm -rf ~/lz_tmp; unzip -oq ~/storage/downloads/Lazboring-Android-v5.zip -d ~/lz_tmp && if test ! -d ~/Blutheist_Lazboring_ad/.git; then git clone https://github.com/nilkons-dev/Blutheist_Lazboring_ad.git ~/Blutheist_Lazboring_ad; fi; cd ~/Blutheist_Lazboring_ad && git config user.name "nilkons-dev" && git config user.email "ankan6610@gmail.com" && git fetch -q origin && git checkout -q -f -B main origin/main && cp -a ~/lz_tmp/. . && git add -A && git commit -m "Redesign welcome screen, fix first screen, add settings guide, embed images"; git push -u origin main
```

## বাকি কাজ
ধাপ ২ ও ৩।

## বদলানো ফাইল
- ব্যবহারকারীর অনুরোধে zip-এর নাম আসল নামই থাকবে: Lazboring-Android-v5.zip (project-stepN নয়)।
- এই ধাপে: শুধু HANDOFF.md (নতুন)। কোড বদলানো হয়নি।
- repo-র তুলনায় zip-এ আলাদা: crates/app/build.rs, crates/app/src/controller.rs, crates/app/ui/main.slint, crates/app/ui/screens/settings.slint, crates/app/ui/screens/welcome.slint

## জানা সমস্যা
- v5 কোড এখানে build/test করা হয়নি।
- CI প্রতিবার নতুন signing key বানায়, তাই আগের APK-র উপর আপডেট ইনস্টল হবে না; uninstall করলে অ্যাপের ডেটা মুছবে।
- কমান্ডটি ~/Blutheist_Lazboring_ad ফোল্ডারের পুশ-না-করা লোকাল পরিবর্তন মুছে origin/main থেকে শুরু করে।

## পরবর্তী প্রম্পট
"HANDOFF.md পড়ো। ধাপ ১ শেষ। আমি পুশ/Actions-এর ফল দিচ্ছি। error থাকলে শুধু সেটি ঠিক করো (এক ধাপ), HANDOFF.md আপডেট করে আসল নামে (Lazboring-Android-vN.zip) zip দাও। ব্যাখ্যা ছোট রাখো।"
