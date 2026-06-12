# Publishing paperboy to crates.io

This crate is set up to publish the **client SDK** to [crates.io](https://crates.io)
so other Rust services can `cargo add paperboy`. The default feature is `client`,
so a plain `cargo add paperboy` pulls in only the lightweight HTTP client — none
of the server's axum/lettre/tokio dependencies.

## One-time setup

1. **Have a crates.io account.** Sign in at <https://crates.io> with GitHub.
2. **Create an API token.** Go to <https://crates.io/settings/tokens>, create a
   token scoped to `publish-new` and `publish-update` (you can also scope it to
   the `paperboy` crate once it exists).
3. **Log in locally:**

   ```sh
   cargo login <your-token>
   ```

   This stores the token in `~/.cargo/credentials.toml`. Never commit it.

## Pre-flight checks

Run these before every release; they mirror what crates.io does on its end:

```sh
# Build the published surface (the client SDK) and the server.
cargo build
cargo build --no-default-features --features server

# Lint and test.
cargo clippy --all-features -- -D warnings
cargo test --all-features

# Verify the package builds in isolation from a clean checkout of the tarball.
cargo package
```

`cargo package` also confirms the right files ship. The manifest's `exclude`
keeps `Dockerfile`, `dev.sh`, and `.github/` out of the published tarball — run
`cargo package --list` to see exactly what gets uploaded.

## Releasing a new version

1. Bump `version` in `Cargo.toml` following [semver](https://semver.org/).
   While the API is pre-`1.0`, breaking changes go in the **minor** slot
   (`0.1.x` → `0.2.0`).
2. Commit the bump and tag it:

   ```sh
   git commit -am "Release v0.1.0"
   git tag v0.1.0
   git push && git push --tags
   ```

3. Publish:

   ```sh
   cargo publish
   ```

   `cargo publish` runs `cargo package` (which builds the crate) before
   uploading, so a broken build never reaches crates.io. Add `--dry-run` to
   rehearse without uploading.

Versions on crates.io are immutable — you cannot overwrite `0.1.0` once it is
published. If you ship a bad release, `cargo yank --version 0.1.0` hides it from
new dependency resolution (existing `Cargo.lock`s keep working), then publish a
fixed `0.1.1`.

## Automated publishing (GitHub Actions)

The repo ships a `release` workflow (`.github/workflows/release.yml`) that
publishes automatically when you push a `v*` tag. For it to work, add your
crates.io token as a repository secret named `CARGO_REGISTRY_TOKEN`:

> Settings → Secrets and variables → Actions → New repository secret

With that in place, the release flow is just:

```sh
# bump version in Cargo.toml, commit, then:
git tag v0.1.0 && git push --tags
```

## After publishing

- Docs build automatically at <https://docs.rs/paperboy>. The
  `[package.metadata.docs.rs]` section pins docs.rs to the default (`client`)
  feature so the published docs match what consumers get.
- The badge/landing page lives at <https://crates.io/crates/paperboy>.
