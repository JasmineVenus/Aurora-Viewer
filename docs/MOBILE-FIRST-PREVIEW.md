# Mobile-first preview

This branch starts from OLIViewer commit 4968679bfef8dcfa7d1a725c9d25c41145feaa7a, with the upstream license and history preserved. It is an independent experimental downstream build.

## Initial changes
- Android credential persistence is deliberately disabled until Android Keystore integration is implemented. Password/MFA/proxy secrets are not saved by the Android credential adapter.
- Firebase build dependencies and Java reporting implementation removed. Other upstream networking and diagnostic paths still require review.
- Phone HUD uses five frequent actions, larger touch targets and no permanent FPS badge; advanced controls remain in the main menu.
- A separate Android application ID prevents overwriting OLIViewer.
- GitHub Actions builds a debug-signed ARM64 APK from source, checks its signature, and uploads a checksum. Debug signing is for testing only, not distribution.

## Acceptance tests before calling it usable
1. Launch and log in with a test account, without storing credentials.
2. Validate portrait/landscape and keyboard safe areas, touch input and camera, reconnect after app backgrounding.
3. Validate chat, inventory, outfits, teleport and script dialogues.
4. Measure rendering performance, heat, memory and battery on physical phones.
5. Verify APK network behaviour and dependencies, then implement Keystore and release signing.

An APK compiling is not proof of a working or security-audited mobile client.
