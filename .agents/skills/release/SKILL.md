---
name: release
description: Release a version of the TillyOS Game Pack - version number, changelog, checks, tag and published packages, from start to finish. Use when the owner names a version to make, such as "make this v1.1", or asks for a release.
---

# Release

"Make this v1.1" is the owner's yes to every step here, including the commit, push and tag. Do them all without asking again. Stop only if something fails or would surprise them.

1. **Version.** v1.1 means `1.1.0`. If they gave none, use the next small one (1.1.0, then 1.1.1) and say so. It must be higher than the last tag.
2. **Look first.** On `main`, run `git fetch --tags` and `git status`. Finished work that is not committed is part of the release: follow `run-checks`, then commit it. Ask if it looks half done, or is not yours and you cannot tell what it is.
3. **Changelog.** Read `git log --oneline LAST_TAG..`, and the changes themselves where that is not clear. Add an entry at the top of `crates/pack/linux/changelog` in the same form, dated with `date -R`, with only what players will notice, in their words. It becomes the release notes. If nothing is noticeable, say "Small fixes".
4. **Number.** Add the version and date at the top of `<releases>` in `crates/pack/linux/*.metainfo.xml`. Change `version` in `Cargo.toml` and run `cargo update --workspace --offline`, which updates `Cargo.lock`.
5. **Push.** Commit as `release: 1.1.0` and push.
6. **Full check.** An ordinary push gets only the quick checks, so start the rest, and wait for every run on this commit to pass:
   ```sh
   gh workflow run release.yml --ref main
   gh workflow run security.yml --ref main
   gh run list --commit "$(git rev-parse HEAD)"
   ```
   If one fails, read `gh run view ID --log-failed`. If a download failed, run it again. Otherwise fix it, push, and check again. Never tag a commit that has not passed.
7. **Tag** that commit, which publishes it to everyone:
   ```sh
   git tag -a v1.1.0 -m "TillyOS Game Pack 1.1.0"
   git push origin v1.1.0
   ```
8. **Check the release.** Wait for the tag's run. Download the files with `gh release download` into a new folder under `target`, run `sha256sum -c SHA256SUMS`, and see that there is a `.deb` and a `.flatpak` for both arm64 and amd64.
9. **Send it to TillyOS laptops.** This puts the new version in the TillyOS APT archive now, not at its daily check:
   ```sh
   gh workflow run games.yml -R macg4dave/TillyOS --ref main
   ```
   When it has passed, see that the version is in `https://macg4dave.github.io/TillyOS/dists/trixie/main/binary-arm64/Packages`.
10. **Report** the link, what players get, and which pictures are still temporary (`git grep Placeholder:`).

Never move or reuse a tag that has published a release: fix the problem and release the next small version.
