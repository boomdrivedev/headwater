#!/bin/sh
# shellcheck disable=SC2016 # awk's programs name their own $0.
# root:workflow-tools' cases: check-workflow-tools.sh holds each
# workflow's bun and Biome to the versions devenv.nix asserts. Each case
# is a scratch folder of its own that holds a copy of the tree's
# workflows and devenv.nix with one break planted, and
# check-workflow-tools.sh runs over it. The tree's own files pass, and
# each break fails, naming the workflow and the break
# (`wrong-input-is-one-table-of-cases-for-each-input`). A case that plants
# nothing fails too, so a break that no longer matches the tree's files
# says so. Each failure is one line, workflow-tools-cases: <case>: <what>,
# with what check-workflow-tools.sh said beneath it.
set -u
here=$(cd "$(dirname "$0")" && pwd)

scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/headwater-workflow-tools-cases.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

# The tree's pins, so the cases follow a move of either.
bun=$(sed -n 's/^ *assert pkgs\.bun\.version == "\(.*\)";$/\1/p' "$here/devenv.nix")
biome=$(sed -n 's/^ *assert pkgs\.biome\.version == "\(.*\)";$/\1/p' "$here/devenv.nix")

status=0
cases=0
fail() {
  echo "workflow-tools-cases: $name: $1" >&2
  status=1
}

if [ -z "$bun" ] || [ -z "$biome" ]; then
  name="the tree's devenv.nix"
  fail "asserts no version of pkgs.bun or of pkgs.biome, so no case can be planted"
  exit 1
fi

# A new case, named $1: a scratch folder of its own with a copy of the
# tree's workflows, in workflows/, and its devenv.nix.
fresh() {
  name=$1
  cases=$((cases + 1))
  case=$scratch/$cases
  mkdir -p "$case/workflows"
  cp "$here"/.github/workflows/*.yml "$case/workflows/"
  cp "$here/devenv.nix" "$case/devenv.nix"
}

# The case's file $1 rewritten by the awk program $2, given the line $3
# and the new line $4; the case fails where the file stays as it was.
rewrite() {
  awk -v line="$3" -v new="${4:-}" "$2" "$case/$1" >"$case/$1.planted"
  if cmp -s "$case/$1" "$case/$1.planted"; then
    fail "plants nothing in $1: no line is $3"
  fi
  mv "$case/$1.planted" "$case/$1"
}
# The first line $2 of the case's file $1 made $3, or taken out where $3
# is empty.
swap() {
  rewrite "$1" '!done && $0 == line { done = 1; if (new != "") print new; next } { print }' "$2" "${3:-}"
}

# check-workflow-tools.sh over the case: it exits $1; where that is 0, it
# says the steps it held, $2; where it is 1, each of the lines after $1
# is among what it said.
expect() {
  sh "$here/check-workflow-tools.sh" "$case/workflows" "$case/devenv.nix" >"$case.said" 2>&1
  exit=$?
  if [ "$exit" -ne "$1" ]; then
    fail "check-workflow-tools.sh exits $exit, not $1:"
    sed 's/^/  /' "$case.said" >&2
    return
  fi
  want=$1
  shift
  if [ "$want" -eq 0 ]; then
    grep -qF -- "$1" "$case.said" || {
      fail "check-workflow-tools.sh passes without saying \"$1\":"
      sed 's/^/  /' "$case.said" >&2
    }
    return
  fi
  for words; do
    grep -qxF -- "check-workflow-tools: $words" "$case.said" || {
      fail "check-workflow-tools.sh does not say \"$words\":"
      sed 's/^/  /' "$case.said" >&2
    }
  done
}

# The line of the case's file $1 that is $2, the first.
at() {
  grep -n -x -F -- "$2" "$case/$1" | sed -n '1s/:.*//p'
}

bun_step="      - uses: oven-sh/setup-bun@v2"
biome_step="      - uses: biomejs/setup-biome@v2"
held="steps of bun: 2, each naming bun $bun; steps of Biome: 1, each naming Biome $biome;"
bun_line="          bun-version: $bun"
biome_line="          version: $biome"

fresh "the tree as it lands"
expect 0 "$held"

fresh "a bun of ci.yml that is not the pin"
swap workflows/ci.yml "$bun_line" "          bun-version: 0.0.1"
expect 1 ".github/workflows/ci.yml:$(at workflows/ci.yml "$bun_step"): the step that uses oven-sh/setup-bun@v2 names bun 0.0.1, devenv.nix asserts bun $bun"

fresh "a bun of pages.yml that is not the pin"
swap workflows/pages.yml "$bun_line" "          bun-version: 0.0.1"
expect 1 ".github/workflows/pages.yml:$(at workflows/pages.yml "$bun_step"): the step that uses oven-sh/setup-bun@v2 names bun 0.0.1, devenv.nix asserts bun $bun"

fresh "a bun step of ci.yml that names no bun-version"
swap workflows/ci.yml "$bun_line" "          bun-version-file: site/package.json"
expect 1 ".github/workflows/ci.yml:$(at workflows/ci.yml "$bun_step"): the step that uses oven-sh/setup-bun@v2 names no bun-version, devenv.nix asserts bun $bun"

fresh "a Biome of ci.yml that is not the pin"
swap workflows/ci.yml "$biome_line" "          version: 0.0.1"
expect 1 ".github/workflows/ci.yml:$(at workflows/ci.yml "$biome_step"): the step that uses biomejs/setup-biome@v2 names Biome 0.0.1, devenv.nix asserts Biome $biome"

fresh "a Biome step of ci.yml with no with"
rewrite workflows/ci.yml '{ if (skip) { skip--; next }; print; if (!done && $0 == line) { done = 1; skip = 2 } }' "$biome_step"
expect 1 ".github/workflows/ci.yml:$(at workflows/ci.yml "$biome_step"): the step that uses biomejs/setup-biome@v2 names no version, devenv.nix asserts Biome $biome"

fresh "a quoted bun-version that is the pin"
swap workflows/ci.yml "$bun_line" "          bun-version: '$bun'"
swap workflows/pages.yml "$bun_line" "          bun-version: \"$bun\""
expect 0 "$held"

fresh "devenv.nix asserts another bun"
swap devenv.nix "    assert pkgs.bun.version == \"$bun\";" '    assert pkgs.bun.version == "0.0.1";'
expect 1 \
  ".github/workflows/ci.yml:$(at workflows/ci.yml "$bun_step"): the step that uses oven-sh/setup-bun@v2 names bun $bun, devenv.nix asserts bun 0.0.1" \
  ".github/workflows/pages.yml:$(at workflows/pages.yml "$bun_step"): the step that uses oven-sh/setup-bun@v2 names bun $bun, devenv.nix asserts bun 0.0.1"

fresh "devenv.nix asserts another Biome"
swap devenv.nix "    assert pkgs.biome.version == \"$biome\";" '    assert pkgs.biome.version == "0.0.1";'
expect 1 ".github/workflows/ci.yml:$(at workflows/ci.yml "$biome_step"): the step that uses biomejs/setup-biome@v2 names Biome $biome, devenv.nix asserts Biome 0.0.1"

fresh "devenv.nix asserts no bun"
swap devenv.nix "    assert pkgs.bun.version == \"$bun\";"
expect 1 "devenv.nix asserts no version of pkgs.bun"

fresh "devenv.nix asserts no Biome"
swap devenv.nix "    assert pkgs.biome.version == \"$biome\";"
expect 1 "devenv.nix asserts no version of pkgs.biome"

fresh "a new workflow whose named step sets up another bun"
cat >"$case/workflows/extra.yaml" <<'EOF'
name: extra
on:
  workflow_dispatch:
jobs:
  first:
    runs-on: ubuntu-latest
    steps:
      - run: |
          echo "bun-version: 0.0.2"
  second:
    runs-on: ubuntu-latest
    steps:
      - name: bun
        uses: oven-sh/setup-bun@v2
        with:
          bun-version: 0.0.3
EOF
expect 1 ".github/workflows/extra.yaml:13: the step that uses oven-sh/setup-bun@v2 names bun 0.0.3, devenv.nix asserts bun $bun"

if [ "$status" -eq 0 ]; then
  echo "workflow-tools-cases: $cases cases hold"
fi
exit "$status"
