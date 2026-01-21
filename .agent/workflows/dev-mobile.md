---
description: Run Flutter mobile app development
---

# Flutter Mobile Agent

This workflow manages Flutter mobile app development.

## Prerequisites

- Flutter SDK installed
- Android Studio or Xcode for simulators
- Physical device or emulator running

## Steps

// turbo-all

1. Get dependencies

```bash
cd c:\Users\wavet\code\sekolah01\mobile
flutter pub get
```

2. Run on connected device/emulator

```bash
cd c:\Users\wavet\code\sekolah01\mobile
flutter run
```

## Build APK

3. Build debug APK

```bash
cd c:\Users\wavet\code\sekolah01\mobile
flutter build apk --debug
```

4. Build release APK

```bash
cd c:\Users\wavet\code\sekolah01\mobile
flutter build apk --release
```

## Build iOS (macOS only)

5. Build iOS app

```bash
cd c:\Users\wavet\code\sekolah01\mobile
flutter build ios --release
```

## Run Tests

6. Run unit tests

```bash
cd c:\Users\wavet\code\sekolah01\mobile
flutter test
```

## Notes

- Debug APK located at: build/app/outputs/flutter-apk/app-debug.apk
- Release APK located at: build/app/outputs/flutter-apk/app-release.apk
