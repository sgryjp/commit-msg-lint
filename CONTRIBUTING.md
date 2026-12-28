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

The Markdown hook does not modify files; the configuration schema and Python formatting hooks may update files.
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

1. Prepare a release change:
   - Update the CLI version in `Cargo.toml`, the non-published Web package version in `web/Cargo.toml`,
     and the pre-commit example's `rev` in `README.md`.
     Run `cargo check --workspace` to update `Cargo.lock` and review the diff.
   - Move the relevant `CHANGELOG.md` entries from Unreleased to a dated release section.
     Review the changes since the previous release for user-visible additions, fixes, and behavior changes,
     and update the comparison links.
     Keep an Unreleased section for future changes.
2. Run the checks described above, including `cargo test --locked --workspace` and `pre-commit run --all-files`
   (or `prek run --all-files`).
   Confirm that `cargo run --locked -- --version` prints the new CLI version.

   Check the release versions with:

   ```sh
   python scripts/check_release_versions.py --check-remote-tag
   ```

   The checker looks for the current literal document formats:
   a single canonical `repo` line immediately followed by an unquoted `rev` line in the README,
   and a `## [Unreleased]` heading followed by a dated `## [version] - YYYY-MM-DD` release heading
   and a single `[Unreleased]:` compare link in the changelog.
   It does not parse Markdown or YAML: text in comments or code blocks can match,
   and passing the check does not guarantee that the examples or links render or work correctly.
   Review those documents when preparing a release.
   Update the checker and its tests if the relevant formats change.
   An absent or unreachable tag produces a warning, not an error:
   the new tag is expected to be absent until it is pushed.
   After the release change merges, the README example will refer to that tag before it exists.
3. Merge the release change into `main` and wait for the Test workflow to pass on the exact commit to be released.
   The release workflow does not wait for tests.
4. Create an annotated tag without a `v` prefix, matching the version, and push it.
   Replace the version and commit below with the release version and verified commit:

   ```sh
   git tag -a 0.0.2 <verified-commit> -m "Release 0.0.2"
   git push origin 0.0.2
   ```

5. Check that the [release workflow](.github/workflows/release.yml) succeeded and
   that the GitHub Release points to the intended tag.
   The workflow generates release notes from GitHub, not from `CHANGELOG.md`;
   review the notes against the changelog and edit them if needed.
   Verify that the pre-commit hook can be installed using the new tag.

The workflow runs on tag pushes and does not publish packages or attach build artifacts.
Tags pushed before the workflow is available do not trigger it retroactively.
The Web demo and configuration schema on GitHub Pages track `main`, not the release tag.

## Updating rumdl

When updating rumdl, update the hook release and the version in this document together.
Run the checks on all Markdown files before and after the update.
