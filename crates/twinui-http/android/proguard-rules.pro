# rustls-platform-verifier's Kotlin half is reached only from Rust, through JNI: R8 must keep
# its names (its AAR ships no rules).
-keep, includedescriptorclasses class org.rustls.platformverifier.** { *; }
