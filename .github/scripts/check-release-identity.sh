#!/usr/bin/env bash
set -euo pipefail

version=$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["package"]["version"], end="")')
test "$TAG" = "$version"
git check-ref-format "refs/tags/$TAG"
git fetch --no-tags https://github.com/sgryjp/commit-msg-lint.git \
  "+refs/tags/$TAG:refs/release-check/tag" \
  "+refs/heads/main:refs/release-check/main"
test "$(git rev-parse 'refs/release-check/tag^{commit}')" = "$EVENT_SHA"
test "$(git rev-parse 'HEAD^{commit}')" = "$EVENT_SHA"
git merge-base --is-ancestor "$EVENT_SHA" refs/release-check/main
