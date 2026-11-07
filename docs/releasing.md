# Releasing twinui

A release is a tag `v<version>` on main, on the commit that sets every crate to that version and
dates its CHANGELOG.md section. Apps pin the tag (docs/versioning.md); nothing is published to
crates.io.

## While working

Each PR that changes what an app sees adds its lines to CHANGELOG.md's `## [Unreleased]`, in its
group (Breaking, Added, Changed, Generated code, Platforms, Fixed, Maintainers), with the commit.
A **Breaking** entry says what the app changes. When the goldens change
(`TWINUI_BLESS=1 cargo test -p twinui-dsl`), say how under **Generated code**. Whether a change
is breaking: docs/versioning.md's table, and `scripts/semver-check` for the Rust API.

## Making one

1. Pick the version. Breaking since the last tag (anything under **Breaking**, or
   `scripts/semver-check` failing): the next minor while 0.x (0.2.3 → 0.3.0), the next major
   from 1.0. Otherwise the next patch.
2. On an up-to-date main with a clean tree, with nijii-rust beside the checkout
   (docs/building-nijii.md):

   ```sh
   CHECK=1 scripts/release 0.2.0   # the checks and scripts/verify, nothing changed
   scripts/release 0.2.0           # …then the version, the dated changelog, the commit and tag
   ```

   The Rust API is checked against the last tag, with cargo-semver-checks (`cargo binstall
   cargo-semver-checks`; the script stops first without it). The first release has no tag before
   it: name the commit, `SEMVER_BASE=434bd08 scripts/release 0.2.0` (main's untagged 0.1.0), in
   both commands.

   It checks the branch, the clean tree, that the tag is new and after the last one, that every
   crate takes the workspace's version, that `[Unreleased]` has entries and no **Breaking**
   group in a non-breaking release; sets `[workspace.package] version` (and both lock files);
   moves `[Unreleased]` to `## [0.2.0] - <date>`; runs `scripts/verify` (the tests and goldens,
   the editor check, the Linux Swift check, every example's Gradle build, nijii's checks and build, the semver
   check against the last tag); then commits `Release v0.2.0` and tags it, with the changelog
   section as the tag's message.
3. What the script can't run, before pushing:
   - nijii's 14 Maestro flows on an emulator: `PORT=5580 scripts/nijii-flows`;
   - `scripts/ui-diff base <last tag>` for nijii's states, when the release changes visuals;
   - `scripts/verify ios` on a Mac (every example built for the simulator), and nijii's flows with
     `SIM=<udid> scripts/nijii-flows-ios`, which need an Xcode as new as macOS. There's no Mac runner
     for twinui, so CI doesn't do either.
4. Push: `git push origin main v0.2.0` (the script prints it). CI runs on main.
5. Check the release from outside: in a scratch app pinned to the tag (docs/using-twinui.md),
   `cargo install --locked --git https://github.com/JacobBanghart/twinui --tag v0.2.0 twinui-cli`,
   then `twinui doctor` and `twinui build android`.

A mistake in a pushed tag isn't fixed by moving the tag (apps' lock files record its commit): make
the next patch release.

## A patch for an older release

Branch from the tag (`git switch -c release-0.2 v0.2.0`), fix, add the changelog entry, then
`RELEASE_BRANCH=release-0.2 scripts/release 0.2.1`, push the branch and tag, and carry the fix to
main.
