#!/bin/sh
# shellcheck disable=SC2016 # awk's programs name their own $0.
# root:release's cases: check-release.sh holds the tree to the spec
# versioning's four requirements of timber's policy for headwater, its
# one component, its paths, its bump and its signer. Each case is a
# scratch folder of its own that holds a copy of the tree's
# .config/timber.toml, Cargo.toml, cliff.toml, flake.nix and
# .github/workflows/publish.yml with one break of the spec's scenarios
# planted,
# and check-release.sh runs over it. The tree's own files pass, and each
# break fails, naming the file and the break
# (`wrong-input-is-one-table-of-cases-for-each-input`). A case that plants
# nothing fails too, so a break that no longer matches the tree's files
# says so. Each failure is one line, release-cases: <case>: <what>, with
# what check-release.sh said beneath it.
set -u
here=$(cd "$(dirname "$0")" && pwd)

scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/headwater-release-cases.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

policy=.config/timber.toml
workflow=.github/workflows/publish.yml
status=0
cases=0
fail() {
  echo "release-cases: $name: $1" >&2
  status=1
}

# A new case, named $1: a scratch folder of its own with a copy of the
# tree's five files.
fresh() {
  name=$1
  cases=$((cases + 1))
  case=$scratch/$cases
  mkdir -p "$case/.config" "$case/.github/workflows"
  for file in "$policy" Cargo.toml cliff.toml flake.nix "$workflow"; do
    cp "$here/$file" "$case/$file"
  done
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
# The line $2 of the case's file $1 made $3, or taken out where $3 is
# empty.
swap() {
  rewrite "$1" '!done && $0 == line { done = 1; if (new != "") print new; next } { print }' "$2" "${3:-}"
}
# The line $3 put in the case's file $1 after its line $2.
after() {
  rewrite "$1" '{ print } !done && $0 == line { done = 1; print new }' "$2" "$3"
}

# check-release.sh over the case: it exits $1, and where that is 1, one of
# its lines names the file $2 and holds the words $3.
expect() {
  sh "$here/check-release.sh" "$case" >"$case.out" 2>"$case.said"
  exit=$?
  if [ "$exit" -ne "$1" ]; then
    fail "check-release.sh exits $exit, not $1:"
    sed 's/^/  /' "$case.out" "$case.said" >&2
    return
  fi
  if [ "$1" -eq 0 ]; then
    grep -q "^release: $policy declares headwater as one component" "$case.out" || {
      fail "check-release.sh passes without saying what holds:"
      sed 's/^/  /' "$case.out" "$case.said" >&2
    }
    return
  fi
  grep -F "release: $2: " "$case.said" | grep -qF -- "$3" || {
    fail "check-release.sh names no $3 in $2:"
    sed 's/^/  /' "$case.said" >&2
  }
}

# The tree as it lands.
fresh "the tree as it lands"
expect 0

# The policy is one component, headwater, of no output, with the prefix v.
fresh "no $policy"
rm "$case/$policy"
expect 1 "$policy" "there is none, so timber would take the whole tree as one component, repository"

fresh "a policy that is not TOML"
echo "this is not TOML" >"$case/$policy"
expect 1 "$policy" "cannot be read as TOML"

fresh "a second [[component]]"
printf '\n[[component]]\nname = "site"\noutputs = []\npaths = ["site/**"]\nprefix = "site-v"\n' >>"$case/$policy"
expect 1 "$policy" 'declares 2 components, "headwater", "site"'

fresh "the component named cli"
swap "$policy" 'name = "headwater"' 'name = "cli"'
expect 1 "$policy" 'the component is named "cli"'

fresh "an output, headwater.tar.gz"
swap "$policy" 'outputs = []' 'outputs = ["headwater.tar.gz"]'
expect 1 "$policy" 'packs the outputs ["headwater.tar.gz"]'

fresh "a projections table"
after "$policy" 'prefix = "v"' 'projections = { "headwater.tar.gz" = "file" }'
expect 1 "$policy" "the component has projections"

fresh "a [build.outputs] table"
printf '\n[build.outputs."headwater.tar.gz"]\ntask = "cli:release"\n' >>"$case/$policy"
expect 1 "$policy" '[build.outputs] builds {"headwater.tar.gz"'

fresh "the prefix headwater-v"
swap "$policy" 'prefix = "v"' 'prefix = "headwater-v"'
expect 1 "$policy" "the component's prefix is \"headwater-v\""

# The paths are what the package is built from.
fresh "the paths without crates/**"
swap "$policy" '  "crates/**",'
expect 1 "$policy" "no path holds crates/headwater-core, a member of the workspace"

fresh "the paths without plugins/**"
swap "$policy" '  "plugins/**",'
expect 1 "$policy" "no path holds plugins/boomdrive, a member of the workspace"

fresh "the paths without .prototools"
swap "$policy" '  ".prototools",'
expect 1 "$policy" "no path holds .prototools, which flake.nix reads"

fresh "the paths without flake.lock"
swap "$policy" '  "flake.lock",'
expect 1 "$policy" "no path holds flake.lock, the lock of the flake"

fresh "a member tools/extra"
after Cargo.toml '  "plugins/boomdrive",' '  "tools/extra",'
expect 1 "$policy" "no path holds tools/extra, a member of the workspace"

fresh "a flake that reads ./nix/extra.nix"
after flake.nix '      revision = self.rev or self.dirtyRev or "unknown";' '      extra = import ./nix/extra.nix;'
expect 1 "$policy" "no path holds nix/extra.nix, which flake.nix reads"

for path in 'site/**' 'openspec/**' '**'; do
  fresh "the paths with $path"
  after "$policy" '  "plugins/**",' "  \"$path\","
  expect 1 "$policy" "the path \"$path\" holds what the package is not built from"
done

# The bump is cliff.toml's.
fresh "a policy with no [version]"
swap "$policy" '[version]'
swap "$policy" 'features_always_bump_minor = true'
swap "$policy" 'breaking_always_bump_major = false'
expect 1 "$policy" "there is no [version], where it gives features_always_bump_minor = true and breaking_always_bump_major = false"

fresh "a policy whose breaking change bumps the major version"
swap "$policy" 'breaking_always_bump_major = false' 'breaking_always_bump_major = true'
expect 1 "$policy" "[version]'s breaking_always_bump_major is true, where it is false"

fresh "a policy whose feature does not bump the minor version"
swap "$policy" 'features_always_bump_minor = true' 'features_always_bump_minor = false'
expect 1 "$policy" "[version]'s features_always_bump_minor is false, where it is true"

fresh "a cliff.toml whose breaking change bumps the major version"
swap cliff.toml 'breaking_always_bump_major = false' 'breaking_always_bump_major = true'
expect 1 cliff.toml "[bump]'s breaking_always_bump_major is true, where it is false"

# The signer is main's workflow publish, and only its provenance counts.
main='https://github.com/boomdrivedev/headwater/.github/workflows/publish.yml@refs/heads/main'
fresh "a policy with no [signers.main]"
swap "$policy" '[signers.main]'
swap "$policy" "workflow = \"$main\""
swap "$policy" 'kinds = ["provenance", "promotion"]'
expect 1 "$policy" "there is no [signers.main], where it lists $main"

fresh "main listing ci.yml"
swap "$policy" "workflow = \"$main\"" 'workflow = "https://github.com/boomdrivedev/headwater/.github/workflows/ci.yml@refs/heads/main"'
expect 1 "$policy" '[signers.main] lists "https://github.com/boomdrivedev/headwater/.github/workflows/ci.yml@refs/heads/main", where it lists'

fresh "main listing refs/heads/beta"
swap "$policy" "workflow = \"$main\"" 'workflow = "https://github.com/boomdrivedev/headwater/.github/workflows/publish.yml@refs/heads/beta"'
expect 1 "$policy" '[signers.main] lists "https://github.com/boomdrivedev/headwater/.github/workflows/publish.yml@refs/heads/beta", where it lists'

fresh "main claiming provenance alone"
swap "$policy" 'kinds = ["provenance", "promotion"]' 'kinds = ["provenance"]'
expect 1 "$policy" "[signers.main]'s kinds are [\"provenance\"], where they are"

fresh "no $workflow"
rm "$case/$workflow"
expect 1 "$policy" "[signers.main] lists $workflow, which is not in the tree"

fresh "a policy with no [acceptance]"
swap "$policy" '[acceptance]'
swap "$policy" 'require = [{ kind = "provenance", signers = ["main"] }]'
expect 1 "$policy" "[acceptance] requires no provenance that main signed"

fresh "an acceptance of laptop's provenance"
swap "$policy" 'require = [{ kind = "provenance", signers = ["main"] }]' 'require = [{ kind = "provenance", signers = ["laptop"] }]'
expect 1 "$policy" "[acceptance] requires no provenance that main signed"

[ "$status" -ne 0 ] || echo "release-cases: check-release.sh passes the tree and fails each break, naming it, in $cases cases"
exit $status
