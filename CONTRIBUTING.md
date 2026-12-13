# Contributing

Thanks for helping. Issues and pull requests are welcome.

- Keep it simple, offline and private: no network calls, ads, analytics or
  trackers will be accepted.
- Run `cargo fmt`, `cargo clippy --workspace` and `cargo test --workspace`
  (and `./gradlew :app:testDebugUnitTest` for Android changes).
- New code types must pass the scan test in `core/tests/scan.rs` and
  `android/app/src/test/.../ScanTest.kt`.
- By contributing you agree your contribution is licensed under Apache-2.0
  (section 5 of the license).
