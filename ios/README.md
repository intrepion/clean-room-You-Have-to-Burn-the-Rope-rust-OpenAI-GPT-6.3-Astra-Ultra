# Bellwake on iOS

Swift owns touch input, the clock display, lifecycle and a Metal view. It reads one opaque RGBA frame from Rust into a reusable texture. Use two fingers to hold a direction and tap Jump. Restart resets the clock. Leaving the app pauses the run.

## Build on an Apple silicon Mac

Use [Xcode 27 with Swift 6.4](https://developer.apple.com/xcode/system-requirements), [XcodeGen](https://github.com/yonaskolb/XcodeGen) and stable Rust. From the repository root, run the following commands.

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
ios/prepare.sh
open ios/Bellwake.xcodeproj
```

Choose the Bellwake scheme and a simulator, then Run. For a device, select your own signing team. The deployment target is iOS 16. Run `ios/prepare.sh` again after changing Rust, the header, project settings or the list of Swift and Metal files. It builds the device and simulator archives, bundles them as an XCFramework and generates the Xcode project.

To build the simulator app without opening Xcode, run the following after preparing the project.

```sh
xcodebuild -project ios/Bellwake.xcodeproj -scheme Bellwake \
  -destination 'generic/platform=iOS Simulator' ARCHS=arm64 CODE_SIGNING_ALLOWED=NO build
```

By default the game shows LOCAL and makes no server request. To opt in, set `BELLWAKE_SERVER` in the Xcode Run scheme environment to the HTTPS base URL of the game service. ONLINE means the service answered version 1. Discovery failure shows OFFLINE. All three states support the same local game.

## Check on the host

With Swift 6.4 and Rust, run `ios/check.sh` from the repository root. This links the real C bridge and checks input, time, focus, pixel access and unavailable-server handling. To check discovery against a running server, set `BELLWAKE_TEST_SERVER=http://127.0.0.1:8080` for that command. On Linux the script only parses UIKit and MetalKit code. A Mac build is required to compile the interface and shader.

## Measure host coverage

Run `ios/check.sh --coverage` with Python 3 and the Swift toolchain's
`llvm-profdata` and `llvm-cov`. The script instruments the two host test
executables and merges their profiles. Read `target/quality/swift.json`
for covered and total counts, or `target/quality/swift-host/sources.txt`
for annotated source. Swift can report regions without exposing branch
counters. In that case the branch metric is `null`.

The report covers `Run.swift` and `Discovery.swift`. Linux uses FoundationNetworking
and macOS exercises the streaming URLSession implementation. The two hosts
compile different lines. Test sources are excluded. The UIKit lifecycle in
`App.swift`, MetalKit presentation in `GameView.swift` and Metal shader
require an iOS simulator or device and are outside this host report.
