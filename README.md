<p align="center">
  <img src="https://img.shields.io/badge/Minecraft-Java%2026.3-5D9C3F" alt="Minecraft Java 26.3">
  <img src="https://img.shields.io/badge/Rust-stable-B7410E?logo=rust&logoColor=white" alt="Rust">
  <a href="https://github.com/sunrise-org/sunrise"><img src="https://img.shields.io/badge/built%20on-Sunrise-F0795A" alt="Sunrise-এর ওপর নির্মিত"></a>
  <img src="https://img.shields.io/badge/platform-Android-2A2470" alt="Android প্ল্যাটফর্ম">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-PolyForm%20Shield%20%2B%20Sunrise%20terms-3B2F7E" alt="PolyForm Shield লাইসেন্স ও Sunrise-এর অতিরিক্ত শর্ত"></a>
  <a href="https://discord.gg/7xcp8Y5nkv"><img src="https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white" alt="Discord-এ যোগ দিন"></a>
</p>

<p align="center">
  <a href="#download"><b>ডাউনলোড</b></a> ·
  <a href="https://discord.gg/7xcp8Y5nkv"><b>Discord</b></a> ·
  <a href="#android-status"><b>Android-এর অবস্থা</b></a> ·
  <a href="roadmap/starling.md"><b>রোডম্যাপ</b></a> ·
  <a href="#mods"><b>মোড</b></a> ·
  <a href="#build-from-source"><b>সোর্স থেকে বিল্ড</b></a> ·
  <a href="CONTRIBUTING.md"><b>অবদান</b></a> ·
  <a href="https://github.com/sunrise-org/sunrise"><b>Sunrise</b></a>
</p>

# FURUES Launcher

**FURUES Launcher (Zenox Launcher প্রকল্প)** হলো Starling-এর Android client এবং Sunrise Rust game engine-এর ওপর তৈরি একটি অনানুষ্ঠানিক Android launcher/client। এই fork-এ কাস্টমাইজ করা engine-টির নাম FURUES। এই প্রকল্পের নিজস্ব পরিবর্তন এবং upstream-এর অবদান আলাদা করে দেখানো হয়েছে [CREDITS.md](CREDITS.md), [LICENSE](LICENSE) ও [THIRD_PARTY_NOTICES.md)-এ। এই README একটি development checkout-এর বিবরণ—যাচাইকৃত stable release-এর নয়। Upstream desktop test বা CI build দেখে Samsung A10-এ performance কিংবা compatibility সম্পর্কে সিদ্ধান্ত নেবেন না।

> এটি Minecraft-এর আনুষ্ঠানিক পণ্য নয়; Mojang বা Microsoft-এর অনুমোদিত বা সংশ্লিষ্টও নয়। FURUES Launcher-এ Minecraft-এর code, asset বা data নেই। Minecraft: Java Edition 26.3-এর আপনার নিজের আইনসম্মতভাবে পাওয়া কপি ব্যবহার করুন।

<a id="download"></a>
## ডাউনলোড

**এই workflow থেকে কোনো stable FURUES release প্রকাশিত হয়নি।** Repository-তে থাকা [Build ZenLauncher APK workflow](.github/workflows/build-apk.yml) `zenlauncher-dev-apk-arm64-v8a` এবং `zenlauncher-dev-apk-armeabi-v7a` নামে development APK artifact আপলোড করে; এগুলো ৯০ দিন রাখা হয়। এগুলো CI artifact, stable release নয়। Workflow-তে release প্রকাশের job নেই এবং release keystore-ও সেট করা নেই। `build_apk.py` `apksigner verify` চালায়, কিন্তু `SUNRISE_ANDROID_KEYSTORE` না দিলে local debug key দিয়ে APK sign করে। এটিকে release signing মনে করবেন না।

Build script-এ বর্তমানে version name `0.9.2` এবং version code `16` লেখা আছে; এর মানে `0.9.2` নামে stable release প্রকাশিত হয়েছে—এমন নয়। Script-এ চারটি ABI-র target আছে, কিন্তু এই workflow শুধু `arm64-v8a` ও `armeabi-v7a` build করে। Samsung A10-এ FPS, loading time বা crash rate সম্পর্কে এখানে কোনো ফল দাবি করা হচ্ছে না; device validation এখনো বাকি।

অ্যাপটি Android 8 বা পরের সংস্করণে চলে (minimum SDK 26), এবং খেলোয়াড়ের নিজের আইনসম্মত Minecraft: Java Edition 26.3 কপির game file ব্যবহার করে। ABI, GPU ও প্রস্তুতির সীমাবদ্ধতার জন্য দেখুন [Android architectures](docs/android-armv7.md)। চাইলে [সোর্স থেকে build করুন](#build-from-source); install করার আগে CI artifact ও signing-এর পার্থক্যটি পড়ুন।

## ফিচারসমূহ

নিচের তালিকায় Starling/Sunrise থেকে পাওয়া এবং source tree-তে থাকা ফিচারগুলো সংক্ষেপে বলা হয়েছে। এটি release acceptance report নয়, FURUES fork-এ device test হয়েছে—এমন দাবি নয়, Samsung A10-এ performance বা compatibility-র প্রমাণও নয়। যেসব বিষয়ে device validation দরকার, সেগুলো এই প্রকল্পের কাজের তালিকায় এখনো খোলা আছে।

- **গেমের আগে launcher:** আলাদা world, mod ও settings-সহ profile; Sunrise registry ও Modrinth-এর mod, resource pack এবং shader pack-এর catalog; এবং install করা content চালু বা বন্ধ করার ব্যবস্থা।
- **ফোনে setup:** Microsoft account দিয়ে sign in করলে Mojang থেকে game file আনা হয় এবং ফোনেই প্রস্তুত করা হয়। এ কাজের জন্য Java runtime অস্থায়ীভাবে আনা হয়, কাজ শেষে সরিয়ে ফেলা হয়; গেমের সব ভাষাই থাকে। প্রস্তুতির সময় ছোট পুকুরে মাছ ধরা যায়, অথবা এই screen-এর জন্য হাতে আঁকা skin-এ থাকা settings বদলানো যায়—প্রস্তুতির অংশ হিসেবে গেমের নিজস্ব চেহারাও এতে আছে। কম্পিউটারে তৈরি resource-ও খোলা যায়।
- **গেম:** singleplayer-এ vanilla world generation, mob, villager, raid, redstone, সব command, HUD ও recipe book আছে। Save vanilla format-এ থাকে এবং app screen ছাড়লেই সংরক্ষিত হয়। 1.8 থেকে 26.2-এর world vanilla-র নিয়মে upgrade হয়। Starling, Sunrise-এর সঙ্গে ঘনিষ্ঠভাবে তাল মিলিয়ে চলে।
- **Touch control:** movement stick থেকে hotbar, chat, command ও F3—সব কাজের control screen-এ আছে। গেমের ভেতরে, world-এ ঢোকার আগেও layout সরানো, আকার বদলানো ও স্বচ্ছ করা যায়; Sneak-কে Hold বা Toggle করা যায়। Bedrock-এর control mode হিসেবে floating/fixed stick বা D-pad বেছে নেওয়া যায়। Tap করলে mob-কে আঘাত করা বা আঙুলের নিচের block ব্যবহার করা যায়; চেপে ধরলে block ভাঙা, mob-এর সঙ্গে interaction বা বাতাসে item ব্যবহার করা যায়। চাইলে aim করার জন্য crosshair ব্যবহার করুন। F3 চেপে ধরলে chunk border, hitbox, tooltip ইত্যাদির combination আসে। Pick Block ও player list-এর জন্য আলাদা button চালু করা যায়। Block ভাঙলে বা stack ভাগ করলে ফোন vibration দিতে পারে; gyroscope দিয়ে aim করাও যায় (default-এ বন্ধ)। প্রস্তুতির পর Mojang-এর sample repository থেকে Bedrock-এর button আনা হয়; Starling-এ শুধু তাদের নাম ও hash থাকে। না এলে Starling-এর নিজস্ব button ব্যবহার হয়।
- **নিজের মতো control:** **H > Controls > Customize Controls** অথবা **Options > Controls > Customize Layout** খুলুন। Horizon Android editor-এ MCPE ও GoyControl, আলাদা preset, undo/redo, button-এর মাপ, রং, visibility এবং সর্বোচ্চ তিনটি input binding আছে। **Look while interacting**-এ attack ও use/place gesture-ও আছে; **360-degree movement** default-এ বন্ধ। দেখুন [Android controls](docs/android-controls.md)।
- **Bedrock Inventory:** creative inventory-তে item এবং আপনার inventory পাশাপাশি দেখা যায়; ছয় সারির item ও 2×2 crafting grid আছে, আর tap করলে পুরো stack নেওয়া যায়। এটি default-এ চালু; Java layout চাইলে **Options > Controls** থেকে বন্ধ করুন।
- **নাম ও skin:** **Options > Skin Customization**-এ world-এ ব্যবহৃত নাম এবং নিজের file বা `Starling/skins` থেকে skin বেছে নিন—classic বা slim। Starling দিয়ে skin PNG খুললে সেটি সঙ্গে সঙ্গে পরা হয়।
- **ফোনের keyboard:** যেকোনো screen-এ text field-এ tap করলে keyboard আসে; পাশে tap করলে বন্ধ হয়। Chat, sign ও book-এ suggestion, autocorrect, swipe typing এবং clipboard চলে; command ও search-এ autocorrect থাকে না। Chat bar-এ Paste button আছে। একটিমাত্র completion মিললে Enter command সম্পন্ন করে—যেমন `/gamemode c` দিলে `/gamemode creative` চলে।
- **Horizon Android থেকে আসা:** setup-এর সময় বা title screen-এ Starling আপনার world ও resource pack নিয়ে আসার প্রস্তাব দেয় এবং সেগুলোর কপি করে; Horizon Android-এ মূলগুলো থাকে।
- **ফোনের file সহজে পাওয়া:** world, resource pack, shader pack, mod ও screenshot ফোনের storage-এর `Starling` folder-এ থাকে, যা file manager দিয়ে খোলা যায়। প্রথমবার access দিতে অস্বীকার করলেও **Open Pack Folder** button দিয়ে পরে আবার প্রস্তাব নেওয়া যায়। Starling দিয়ে `.starling` file বা mod খুলে pack, world বা mod যোগ করুন; ফোনের file manager দিয়ে world folder হিসেবে export-ও করা যায়।
- **ফোনের জন্য তৈরি:** প্রথম start-এ device অনুযায়ী settings বেছে নেওয়া হয়; FPS, memory ও temperature দেখানো stats overlay-ও আছে।
- **Frostline Glass interface:** পুরো launcher-এ FURUES-এর নিজস্ব deep-navy ও ice-cyan palette, হালকা translucent rounded panel, frosted rim, gradient action button, glass navigation rail এবং বড় screen-এ quick-access card grid রয়েছে। এটি Cryogenic-এর visual mood থেকে অনুপ্রাণিত, কিন্তু তাদের source code, logo বা UI asset কপি করে তৈরি নয়। Source-এ implementation আছে; Android build ও device preview এখনো বাকি।
- **ভিডিও wallpaper (implementation চলছে; validation বাকি):** ব্যবহারকারীর দেওয়া Cryogenic bundle থেকে Yellow ও Purple full-MP4 launcher background বেছে নেওয়া যায়। Android MediaCodec সম্পূর্ণ `background01` video loop করে; renderer frame-কে 384×216 HUD texture-এ ছোট করে। শুধু দুইটি full-screen background clip bundle-এ আছে—hero, portrait ও file-manager সংস্করণ নেই। দুই MP4 মিলে প্রতিটি APK-র আকারে 56,047,223 byte যোগ করে। কোনো বর্তমান build বা device test playback, lifecycle handling কিংবা performance যাচাই করেনি।
- **Sunrise-এর নিজস্ব সুবিধা:** Sunrise settings screen (**Options > Sunrise Settings**), graphics preset এবং আরও কিছু—vanilla-র চেহারা বদলাতে পারে এমনগুলো default-এ বন্ধ। দেখুন [Settings](https://playsunrise.net/docs/settings)।
- **Resource pack ও data pack:** resource pack কাজ করে; data pack function, predicate ও item modifier load করে।
- **Server:** offline-mode server এবং Velocity-এর মতো proxy-র পেছনের server-ও চলে; resource pack, রঙিন chat, boss bar, sign, workstation menu (enchanting, anvil, smithing…), flight এবং server-নির্ধারিত attribute-ও আছে। Plugin server-এর dialog, chat button, custom armor (ItemsAdder, Nexo), mob-এর সঙ্গে চলা model (ModelEngine, BetterModel) ও clickable furniture চলে। Touch stick-এ Free Direction, D-pad বা Analog বেছে নেওয়া যায়; GrimAC-এর মতো anticheat-এর জন্য পছন্দটি server অনুযায়ী মনে রাখা হয়।
- **Shader pack:** Complementary, MakeUp, BSL, Photon ও Bliss-এর মতো Iris ও OptiFine pack ফোনে চলে; load হওয়ার সময় translate হয়। Sunrise-এর WGSL pack এবং Starling ray tracing-ও আছে। Pack-গুলো `Starling/shaderpacks`-এ রাখুন, তারপর **Options > Sunrise Settings > Shaders** থেকে বেছে নিন। দেখুন [রোডম্যাপ](roadmap/starling.md)।
- **Starling Visuals:** ফোনের জন্য তৈরি Starling-এর নিজস্ব shader pack app ও প্রতিটি profile-এর সঙ্গে আসে। **Shaders** tab থেকেই বেছে নিন ([packaging/shaderpacks/starling-visuals](packaging/shaderpacks/starling-visuals); release page-এ `StarlingVisuals.zip`-ও আছে)। এতে সূর্যের আলো ও ছায়া, ঢেউ ও গভীরতাসহ পানি, নিচু জায়গা ও ভোরে ঘন haze, গাছের ফাঁকে সূর্যরশ্মি ও মেঘ, bloom এবং হাতে থাকা মশাল থেকে আলো রয়েছে।
- **Mod:** Sunrise registry থেকে content mod এবং আপনার নির্দিষ্ট Starling-এর জন্য তৈরি native mod install করা যায়। দেখুন [Mod](#mods)।

<a id="android-status"></a>
## Android-এর অবস্থা

নিচের তালিকা Starling Android port থেকে পাওয়া অবস্থা; এটি বর্তমান FURUES stable release বা device validation-এর ফল নয়। Game engine-এর desktop parity audit আছে [Sunrise project status-এ](https://github.com/sunrise-org/sunrise#project-status); সেটি Android test-এর বিকল্প নয়। Upstream roadmap [এখানে](roadmap/starling.md)।

| অংশ | অগ্রগতি | বিবরণ |
| --- | --- | --- |
| Singleplayer game | <img src="docs/media/progress/100.svg" alt="১০০ শতাংশ"> | Desktop-এর মতো Sunrise game |
| Touch control | <img src="docs/media/progress/100.svg" alt="১০০ শতাংশ"> | সব কাজের জন্য editable layout ও নিজস্ব button; stick, D-pad বা server-এ Free Direction; Mojang থেকে আনা Bedrock button |
| Starling folder, `.starling` file ও mod | <img src="docs/media/progress/100.svg" alt="১০০ শতাংশ"> | Starling দিয়ে pack, world, mod ও game file খোলা যায় |
| Resource pack | <img src="docs/media/progress/100.svg" alt="১০০ শতাংশ"> | Server pack-ও চলে, game আটকে না রেখে load হয় |
| Performance tuning | <img src="docs/media/progress/95.svg" alt="৯৫ শতাংশ"> | Phone অনুযায়ী settings; দুর্বল ফোনে resolution ২৫% পর্যন্ত নামানো যায়; mid-range ফোনের মাপ এখনো নেওয়া হয়নি |
| Settings | <img src="docs/media/progress/100.svg" alt="১০০ শতাংশ"> | যে option কাজ করে না তা ধূসর; ফোনে ব্যবহার করা যায় না এমন option লুকানো থাকে |
| Mod | <img src="docs/media/progress/95.svg" alt="৯৫ শতাংশ"> | Launcher ও game-এ Sunrise registry; content mod এবং প্রতিটি Starling-এর জন্য তৈরি native mod (64-bit ARM); mixin-সহ mod একসঙ্গে build হয় |
| Server | <img src="docs/media/progress/100.svg" alt="১০০ শতাংশ"> | Offline-mode server ও proxy, dialog, chat button/link এবং sign-in করা account-সহ secure chat |
| Server plugin | <img src="docs/media/progress/100.svg" alt="১০০ শতাংশ"> | যেকোনো pack-এর custom armor, mob-এ চলা animated model, block/item display, clickable furniture, item cooldown ও shadow ছাড়া HUD text |
| Anticheat server-এ চলাচল | <img src="docs/media/progress/95.svg" alt="৯৫ শতাংশ"> | Server অনুযায়ী Free Direction, D-pad বা Analog; GrimAC ও Pika-তে পরীক্ষায় pull-back হয়নি। Vanilla-র পূর্বাভাসমতো block ভাঙে—জায়গায় ঢোকার আগে dig করে। ViaVersion-সহ কিছু পুরোনো server-এ এখনো pull-back হয় |
| Shader pack | <img src="docs/media/progress/95.svg" alt="৯৫ শতাংশ"> | Complementary, MakeUp, BSL, Photon ও Bliss ফোনে চলে, Shader Options-সহ; কিছু effect এখনো আলাদা |
| APK build (এই fork) | শুধু CI | `.github/workflows/build-apk.yml` `arm64-v8a` ও `armeabi-v7a` development artifact build করে; default-এ debug key দিয়ে sign হয়; stable প্রকাশ বা release signing যাচাই হয়নি |
| LAN-এ খেলা ও invite | <img src="docs/media/progress/95.svg" alt="৯৫ শতাংশ"> | Game-এর ভেতরে Sunrise এবং Play with Friends invite code; ফোনে খুব কম পরীক্ষা হয়েছে |
| Physical controller | <img src="docs/media/progress/100.svg" alt="১০০ শতাংশ"> | Android gamepad ফোনে পরীক্ষা করা হয়েছে |
| ফোনে setup | <img src="docs/media/progress/100.svg" alt="১০০ শতাংশ"> | Official 26.3 file থেকে ফোনে প্রস্তুত হয়; Java-ও আনা হয়; কাজের সময় মাছ ধরা ও হাতে আঁকা settings ব্যবহার করা যায় |
| Microsoft account sign-in | <img src="docs/media/progress/100.svg" alt="১০০ শতাংশ"> | প্রথম start-এ ও game-এর ভেতরে (title screen-এর কোণায়); ফোনে code ও ownership check কাজ করে |

Title screen-এর account button থেকে সংরক্ষিত Microsoft, Ely.by ও offline profile-ও পরিচালনা করা যায়। Switching, registration ও provider compatibility জানতে দেখুন [Android accounts](docs/android-accounts.md)।

ARMv7 build-এর নির্দেশনা এবং GPU/memory সীমাবদ্ধতা [Android architectures](docs/android-armv7.md)-এ আছে। Packaging script ARM64, ARMv7, x86 ও x86_64 চিনতে পারে, কিন্তু repository-র CI workflow শুধু ARM64 ও ARMv7 development artifact build করে; সেগুলো release-sign করা নয়।

Local crash report, Android exit history এবং ঐচ্ছিক CPU/GPU performance recording **Options → Diagnostics**-এ পাওয়া যায়। Diagnostic ZIP export করে দেখে নিন, তারপর bug report-এর সঙ্গে share করুন। ZIP-এর বিষয়বস্তু, সীমা ও নিয়ন্ত্রণের জন্য দেখুন [Android diagnostics](docs/android-diagnostics.md)। Install করার আগে বা startup-এ তাড়াতাড়ি ব্যর্থ হলে Diagnostics আলাদা window-তেও খোলে; game চালু না করেই পেতে app icon-এ long-press করুন।

<a id="mods"></a>
## Mod

Starling-এ Sunrise-এর mod চলে। Launcher বা game-এর catalog থেকে install করুন, অথবা mod file Starling দিয়ে খুলুন; তারপর সেটি **Options > Mods**-এ দেখা যাবে।

- **Content mod** (`.smod`): block, item, recipe, loot, model ও texture—কোনো code লাগে না, compile-ও করতে হয় না।
- **Native mod (শুধু 64-bit ARM):** Rust mod। Catalog থেকে install করে **Options > Mods > Compile** চাপুন। Build service আপনার নির্দিষ্ট Starling-এর জন্য library তৈরি করে; আগে তৈরি থাকলে কয়েক সেকেন্ডে game restart হয়। চালু থাকা mixin-যুক্ত mod এক library হিসেবে একসঙ্গে build হয়; একটি mod build না হলে সেটি বাদ দিয়ে অন্যগুলো চালু থাকে। Internet দরকার, update-এর পর আবার compile করতে হয়। Native mod game-এর অংশ হিসেবে চলে, তাই কেবল বিশ্বাস করেন এমন mod install করুন। [Starling কীভাবে এগুলো build করে](docs/starling-native-mods.md) দেখুন; [wrench](native-mods/wrench) একটি উদাহরণ। অন্য app architecture-এ এই সীমাবদ্ধতা ব্যাখ্যা করা হয় এবং compile করার সুবিধা দেওয়া হয় না।
- **Native mod-এ game বন্ধ হয়ে গেলে:** Starling mod-টির নাম জানায় এবং সেটি বন্ধ করে চালানোর, অথবা native mod ছাড়া শুরু করার প্রস্তাব দেয়।
- **Horizon `.hmod` package:** Launcher-এ adoption path আছে, তবে সব mod-এর compatibility নিশ্চিত নয়। এই checkout-এ adopter-এর `starling-origin.sha256` provenance file native build input থেকে বাদ দেওয়া হয়েছে এবং import regression test যোগ হয়েছে; এই workspace-এ কোনোটিই compile বা run করা হয়নি। Focused test এবং device-এ import/compile flow পাস না করা পর্যন্ত `.hmod` support-কে যাচাই না হওয়া হিসেবে ধরুন। নতুন mod Sunrise-এর জন্য তৈরি করুন: দেখুন [mod তৈরির নির্দেশনা](docs/modding/src/introduction.md)।

Java mod (Fabric, NeoForge, Forge) চলে না: game-এ Java নেই।

<a id="build-from-source"></a>
## সোর্স থেকে build

Developer-দের জন্য। [`tools/ci/rust-version`](tools/ci/rust-version)-এ নির্দিষ্ট Rust version ব্যবহার করুন; `tools/ci/rustup_install.sh` দিয়ে সেটি ও `rust-src` component install করুন। Android build-এর জন্য `aarch64-linux-android` target, [cargo-ndk](https://github.com/bbqsrc/cargo-ndk), Android SDK (build-tools 35.0.0, platform 36, NDK r28c), JDK 25 এবং Python 3.10 বা নতুন সংস্করণও লাগবে। ধাপে ধাপে arm64 build ও profile flag-এর জন্য workflow-টাই অনুসরণযোগ্য উদাহরণ।

```sh
git clone https://github.com/sorufabegum374-blip/zenlauncher.git
cd zenlauncher
python packaging/android/build_apk.py            # target/android/-এ development APK তৈরি হবে
```

Build-এ host JDK দিয়ে মূল exporter class compile হয় এবং যাচাই করা bundle package করা হয়। `SUNRISE_MINECRAFT_DIR` সেট করলে সেটিকে শুধু পড়ার উৎস হিসেবে ব্যবহার করা হয়; না হলে checksum-এ বাঁধা compilation input ignored build cache-এ download হয়। Minecraft jar, library বা asset APK-তে package করা হয় না।

Setup-এর হাতে আঁকা skin Pillow-সহ `python packaging/lowbudget/make.py` চালিয়ে `packaging/lowbudget/pack`-এ তৈরি হয়; APK এই folder-টিই বহন করে।

APK-তে game file থাকে না। ফোনে Starling Mojang-এর server থেকে সেগুলো download করে প্রস্তুত করে। কম্পিউটারে আগে প্রস্তুত করতে চাইলে Sunrise-এর মতোই Minecraft: Java Edition 26.3-এর **আপনার নিজের কপি** থেকে resource তৈরি হবে; `research-lock.json`-এর checksum দিয়ে তা যাচাই করা হয়:

1. **Client:** Official launcher দিয়ে Java Edition install করে 26.3 একবার চালান। Sunrise launcher-এর game directory থেকে `versions/26.3/`, `libraries/` ও `assets/` পড়ে। অন্য জায়গায় থাকলে `--minecraft-dir` দিন বা `SUNRISE_MINECRAFT_DIR` সেট করুন।
2. **Server jar:** Launcher-এর `versions/26.3/26.3.json`-এ থাকা `downloads.server.url` থেকে 26.3 server jar নিন। `--server-jar` দিয়ে path দিন বা `SUNRISE_SERVER_JAR` সেট করুন।

```sh
cargo run --release -p sunrise-prepare -- --prepare --server-jar ~/Downloads/server.jar   # JDK 25 লাগবে
```

প্রস্তুত file gitignored `.local/sunrise-client/26.3`-এ থাকবে। Folder-টি zip করে `.starling` নাম দিন, তারপর Starling দিয়ে খুলুন। এটি game থেকে তৈরি—কখনো commit বা share করবেন না।

## অবদান

Issue ও pull request স্বাগত; দেখুন [CONTRIBUTING.md](CONTRIBUTING.md)। Game-এর পরিবর্তন upstream [Sunrise](https://github.com/sunrise-org/sunrise)-এ জমা দিন; Starling হলো তার চারপাশের Android app।

## লাইসেন্স ও upstream-কে কৃতিত্ব

এই fork-এ থাকা মূল notice ও license-এর বাধ্যবাধকতা বহাল; FURUES নাম দেওয়ায় সেগুলো বদলে যায় না। দেখুন [LICENSE](LICENSE), [LICENSING.md](LICENSING.md), [CREDITS.md](CREDITS.md) এবং [third-party notice](THIRD_PARTY_NOTICES.md)। Tree-তে Starling-এর Android client ও Sunrise Rust game engine আছে; Horizon থেকে আসা code ও dependency নিজ নিজ license অনুযায়ী থাকে। Minecraft, Mojang Synergies AB-এর trademark; Minecraft-এর code ও asset Mojang এবং Microsoft-এর মালিকানাধীন এবং [Minecraft EULA](https://www.minecraft.net/en-us/eula)-এর আওতায়। প্রস্তুত resource খেলোয়াড়ের নিজের কপি থেকে তৈরি হয়, এখানে প্রকাশ করা হয় না।

## প্রকল্পের কৃতিত্ব

FURUES/Zenox Launcher-এর সংযোজন Zenox Launcher প্রকল্পকে (FLICXO) কৃতিত্ব দেয়; Starling Android client এবং Sunrise/Horizon-এর অবদানকারীদের upstream কৃতিত্বও বহাল। কাজের বিভাজনের জন্য দেখুন [CREDITS.md](CREDITS.md)। Samsung A10-এ FPS, loading time বা crash rate-এর কোনো ফল এই README-তে দাবি করা হয়নি; device verification এখনো বাকি।
