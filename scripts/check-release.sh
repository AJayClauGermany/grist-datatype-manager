#!/usr/bin/env bash
# Checks that a tag can become a release: it is on `main`, and named after the version in Cargo.toml.
#
#   scripts/check-release.sh v0.1.0
set -euo pipefail
cd "$(dirname "$0")/.."

fail() {
  echo "error: $1" >&2
  exit 1
}

tag="${1:?usage: scripts/check-release.sh <tag>}"
version="$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml)"

[[ "$tag" == "v$version" ]] ||
  fail "the tag is $tag, but Cargo.toml says $version. Change the version on main first, then tag that commit"
git merge-base --is-ancestor "$tag^{commit}" origin/main ||
  fail "$tag is not on main. Merge it first, then tag main"
