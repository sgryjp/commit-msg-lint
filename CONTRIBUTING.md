# Contributing

This repository validates a Rust CLI and Markdown documents.
For agent-specific workflows, see [AGENTS.md](AGENTS.md), which is the authoritative guide.

## Required tools

- Stable Rust toolchain, including `cargo`
- Python 3.11 or later
- pre-commit 4.4.0 or later, or a compatible current version of prek

Install either pre-commit or prek as your hook runner.
Use the installation method appropriate for your environment, and make sure you have the latest release.

```sh
python -m pip install --user --upgrade pre-commit
# or
python -m pip install --user --upgrade prek
```

## Development and validation

Build the native CLI into `target/debug/`:

```sh
cargo build --locked
```

Run all Rust tests:

```sh
cargo test --locked --workspace
```

### Tests for ignored messages

Use `lint` and `lint_filtered` in `tests/library_ignore.rs` to cover matching and filtering.
Keep CLI cases focused on input selection, configuration, diagnostics, and exit codes.
For `--edit`, give the file and standard input different expected outcomes.

### Configuration schema

The generated `site/commit-msg-lint.schema.json` is published on GitHub Pages and tracks `main`.
Run the schema synchronization tests with:

```sh
python -B -m unittest discover -s tests -p test_sync_config_schema.py
```

When configuration behavior changes, regenerate and check it with the pre-commit hooks:

```sh
pre-commit run --all-files
# or
prek run --all-files
```

The schema hook always runs without filenames.
If the generated schema differs, the hook updates the file and fails so that you can review it.
It also fails if the file is missing, deleted, or untracked, even if an untracked file already has the expected content.
Review the schema, stage it with `git add site/commit-msg-lint.schema.json`, and rerun the checks.
If generation fails, the existing file is preserved; fix the reported error and rerun the hook.

## Web demo

For local development, install Node.js 22 and run this setup from the repository root:

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-pack
npm ci
```

Build or rebuild the demo from the repository root:

```sh
python scripts/build_demo.py
```

Use `python3` if your system does not provide `python`.
The script builds both the WebAssembly package and the JavaScript bundle.
Pass `--release` to use the optimized WebAssembly build that GitHub Pages uses.

Serve the generated files over HTTP rather than opening `site/index.html` directly:

```sh
cd site
python -m http.server 8000
```

Open <http://localhost:8000/> in a browser.
The generated `site/pkg/` directory and `site/app.js` bundle are ignored by Git.
The bundle includes CodeMirror locally; messages are linted in the browser, not sent to a server.

Run the simulated Web UI tests:

```sh
node --test tests/site-ui.test.cjs
```

Run the generated-WASM integration and real-browser tests after building the demo:

```sh
WASM_PKG_DIR=site/pkg node --test web/tests/site-wasm.test.cjs
npx playwright install chromium
npm run test:browser
```

Also check editor wave and point visibility, keyboard navigation, and screen-reader access manually.

The [Pages workflow](.github/workflows/pages.yml) builds and deploys the demo on pushes to `main`
and can also be run manually.
The repository's GitHub Pages source must be set to GitHub Actions.

## Markdown documents

Write user-facing documentation for developers familiar with Git and the command line.
Avoid explaining basic concepts unnecessarily, but explain this tool's behavior, limitations,
and important differences from Git.
Use clear, concise language without omitting important conditions.

The user-facing references describe the current implementation.
When changing CLI behavior, configuration, or lint rules,
update the relevant documents and examples alongside the code and tests.
When updating the `unicode-width` crate or Unicode data, update the documented versions and conformance tests,
and describe the change in the release notes.

The design documents under `docs/design/` describe the current implementation.
When changing the implementation they cover, update them in the same change as the code.

Focus on behavior and design decisions rather than implementation names.
End with a short “Related files” list of key navigation starting points, not an exhaustive inventory.
Use public interface names when needed.

Tracked Markdown files are checked with rumdl using `.rumdl.toml`, except `GLOSSARY.md`,
which is maintained in the domain-modeling skill's format.
The line-length rule uses a limit of 120 display columns, with exceptions for some long lines.
The CJK spacing rule checks for spaces between CJK text and adjacent ASCII letters or digits.
It also checks the outside of links and inline code, even when their text is Japanese;
use `<!-- rumdl-disable-line MD089 -->` for such cases rather than adding unnecessary spaces.
Run all checks through your hook runner:

```sh
pre-commit run --all-files
# or
prek run --all-files
```

The Markdown hook applies automatic fixes in place
(except `MD089`, which is marked unfixable in `.rumdl.toml`),
and the configuration schema, Python formatting, and Web formatting hooks may also update files.
To check or fix specific Markdown files directly, install rumdl separately:

```sh
cargo install --locked rumdl --version 0.4.2
rumdl check README.md docs/references/cli.md
rumdl check --fix README.md docs/references/cli.md
```

The hook installs its own copy, so a separate installation is optional.
Review the diff after fixing and address any remaining diagnostics by hand,
preserving the Markdown structure and meaning.

## Python scripts and tests

The hook runner uses Ruff to lint and format Python files under `scripts/` and top-level Python files under `tests/`.
It also runs Pyrefly against both Linux and Windows targets, independently of the host platform.
The tool versions are pinned in `.pre-commit-config.yaml`; the hook runner installs them automatically.

Run the checks with:

```sh
pre-commit run ruff-check --all-files
pre-commit run ruff-format --all-files
pre-commit run pyrefly-check --all-files
# or replace pre-commit with prek
```

The formatter modifies files when needed.
Review its changes and rerun the checks.

The schema synchronization and release version tests run on Linux and Windows in CI,
including with the minimum supported Python version.
The pre-commit integration test runs on Linux.

## Git hooks

Enable the pre-commit checks, including schema synchronization, and commit-message checks:

```sh
pre-commit install --hook-type pre-commit --hook-type commit-msg
# or
prek install --hook-type pre-commit --hook-type commit-msg
```

The `commit-msg` hook runs this repository's `commit-msg-lint` with `cargo run --locked`.
A commit fails if the message has errors.
Warnings alone do not cause failure.

## Releases

The [release workflow](.github/workflows/release.yml) builds binaries and creates a GitHub Release.
It runs `verify-binstall`, then publishes the crate through the `crates-io` GitHub environment.
After the one-time bootstrap, publishing uses OIDC through `rust-lang/crates-io-auth-action`.

Protect release tags so only authorized maintainers can create or change them.
Restrict access to the `crates-io` environment and configure its protection rules and tag deployment policy so
that only authorized releases can publish; approve the deployment if required.
Environment protection does not replace checking the Test workflow before pushing the tag.

### One-time crates.io bootstrap

Before the first crates.io publication, configure the GitHub `crates-io` environment:

1. Set the environment variable `CRATES_IO_BOOTSTRAP_VERSION` to the exact release version, without a `v` prefix.
2. Create an expiring crates.io token with only the `publish-new` endpoint scope and the `commit-msg-lint` crate scope.
   Set the environment secret `CRATES_IO_BOOTSTRAP_TOKEN` to that token.
3. Follow the release procedure below.
   The workflow uses the token only when the variable exactly matches the release version.
   A mismatch or missing token fails the publish job, without falling back to OIDC.
4. After the first version is published,
   register a trusted publisher for the crate on crates.io with repository owner `sgryjp`, repository `commit-msg-lint`,
   workflow filename `release.yml`, and environment `crates-io`.
5. Delete the `CRATES_IO_BOOTSTRAP_VERSION` environment variable and `CRATES_IO_BOOTSTRAP_TOKEN` secret,
   and revoke the bootstrap token on crates.io.
   Do not define either name at repository or organization scope: those values could be used as fallbacks.
   With the variable unset, subsequent releases use OIDC.

### Release procedure

1. Prepare a release change:
   - Update the CLI version in `Cargo.toml`, the non-published Web package version in `web/Cargo.toml`,
     and the pre-commit example's `rev` in `README.md`.
     Run `cargo check --workspace` to update `Cargo.lock` and review the diff.
   - Move the relevant `CHANGELOG.md` entries from Unreleased to a dated release section.
     Review the changes since the previous release for user-visible additions, fixes, and behavior changes,
     and update the comparison links.
     Keep an Unreleased section for future changes.
2. Commit the release change, then run the checks from a clean checkout,
   including `cargo test --locked --workspace` and `pre-commit run --all-files` (or `prek run --all-files`).
   Confirm that `cargo run --locked -- --version` prints the new CLI version.
   Review the crate contents and validate the package without uploading it:

   ```sh
   cargo package --locked -p commit-msg-lint --list
   cargo publish --locked -p commit-msg-lint --registry crates-io --dry-run
   ```

   Check the list for missing files and unintended files, including secrets.
   The dry run packages and builds the crate; do not bypass verification with `--no-verify`.
   Check the release versions with:

   ```sh
   python scripts/check_release_versions.py --check-remote-tag
   ```

   The checker reports an absent or unreachable tag as a warning and does not fail the check.

   The new tag is expected to be absent until it is pushed.
   After the release change merges, the README example may refer to the tag before it is created.
3. Merge the release change into `main` and wait for the Test workflow to pass on the exact commit to be released.
   The tag-triggered release workflow does not wait for the Test workflow.
4. Create an annotated tag without a `v` prefix, matching the version, and push it.
   Replace the version and commit below with the release version and verified commit:

   ```sh
   git tag -a 0.0.2 <verified-commit> -m "Release 0.0.2"
   git push origin 0.0.2
   ```

5. Check that all jobs in the release workflow, including `verify-binstall` and crates.io publishing, succeeded.
   Confirm that the GitHub Release points to the intended tag and has all expected assets: archives for Windows x86-64,
   Linux GNU x86-64 and ARM64, and macOS x86-64 and ARM64, plus `SHA256SUMS`.
   The workflow generates release notes from GitHub, not from `CHANGELOG.md`;
   review the notes against the changelog and edit them if needed.
   Verify that the pre-commit hook can be installed using the new tag.
6. Confirm the exact version is listed on [crates.io](https://crates.io/crates/commit-msg-lint) and is not yanked.
   Allow for registry propagation if it is not immediately visible.
   In separate empty installation directories,
   install that exact version from crates.io with `cargo install` and with `cargo binstall`,
   and check each installed binary's `--version` output.
   For binstall, use `--strategies crate-meta-data` to require the GitHub Release archive;
   do not allow a registry binary or source-build fallback to mask an archive problem.
   With cargo-binstall installed, the following Unix shell example uses new, empty paths;
   replace `0.0.2` with the release version:

   ```sh
   cargo install --locked --registry crates-io --version '=0.0.2' --root /tmp/commit-msg-lint-registry commit-msg-lint
   /tmp/commit-msg-lint-registry/bin/commit-msg-lint --version
   cargo binstall --strategies crate-meta-data --version '=0.0.2' --install-path /tmp/commit-msg-lint-binstall --no-confirm commit-msg-lint
   /tmp/commit-msg-lint-binstall/commit-msg-lint --version
   ```

### Recovering a partial release

A GitHub Release can exist even if a later job fails.
Inspect the failed job, the tag, and the existing release and assets before retrying;
do not move the tag or blindly recreate the release.
If the release job succeeded and a later job failed, first check the publish state as described below.
After correcting the cause, rerun only failed jobs so the successful release creation is not repeated,
provided that the rerun will not republish an existing version.
Reruns use the original workflow definition; if that definition needs fixing,
do not assume a rerun will pick up the fix.
If release creation itself failed after creating the release,
stop and resolve the existing release and assets with a reviewed recovery plan before rerunning a job
that uses `gh release create`.

If the publish result is uncertain, first check the exact version on crates.io, including whether it is yanked,
and allow for propagation.
If the version exists, do not publish it again; investigate the job result instead.
If the registry state cannot be confirmed, wait and investigate rather than retrying.
Only retry publishing after confirming the version is absent and correcting the failure.
Never move or reuse a tag to force a retry.

Tags pushed before the workflow was available do not trigger it retroactively.
The Web demo and configuration schema on GitHub Pages track `main`, not the release tag.

## Updating rumdl

When updating rumdl, update the hook release and the version in this document together.
Run the checks on all Markdown files before and after the update.
