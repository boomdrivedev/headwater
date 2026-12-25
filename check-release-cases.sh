#!/bin/sh
# shellcheck disable=SC2016 # awk's programs name their own $0.
# root:release's cases: check-release.sh holds the tree to the spec
# versioning's requirements of timber's policy for headwater, its two
# components, headwater's paths, its bump, its signers and installations,
# and of the workflows. Each case is a scratch folder of its own that
# holds a copy of the tree's .config/timber.toml, Cargo.toml, cliff.toml,
# flake.nix and .github/workflows with one break of the spec's scenarios
# planted, and check-release.sh runs over it. The tree's own files pass, and each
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
workflows=.github/workflows
status=0
cases=0
fail() {
  echo "release-cases: $name: $1" >&2
  status=1
}

# A new case, named $1: a scratch folder of its own with a copy of the
# tree's four files and its workflows.
fresh() {
  name=$1
  cases=$((cases + 1))
  case=$scratch/$cases
  mkdir -p "$case/.config" "$case/$workflows"
  for file in "$policy" Cargo.toml cliff.toml flake.nix; do
    cp "$here/$file" "$case/$file"
  done
  cp "$here/$workflows"/*.yml "$case/$workflows/"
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
# The lines of the case's file $1 from its line $2 up to the first blank
# line after it taken out: a table, or a component with its comment.
cut() {
  rewrite "$1" '!done && $0 == line { skip = 1 } skip && $0 == "" { skip = 0; done = 1 } !skip { print }' "$2"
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
    grep -q "^release: $policy declares headwater, of its archives for x86_64-linux, aarch64-linux and aarch64-darwin" "$case.out" || {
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

# The policy is two components: headwater, of its three archives by the
# cli:dist tasks, with the prefix v, and site, of headwater-site.tar.gz by site:release, with the prefix site-v.
fresh "no $policy"
rm "$case/$policy"
expect 1 "$policy" "there is none, so timber would take the whole tree as one component, repository"

fresh "a policy that is not TOML"
echo "this is not TOML" >"$case/$policy"
expect 1 "$policy" "cannot be read as TOML"

fresh "a third [[component]]"
printf '\n[[component]]\nname = "docs"\noutputs = []\npaths = ["docs/**"]\nprefix = "docs-v"\n' >>"$case/$policy"
expect 1 "$policy" 'declares the components "headwater", "site", "docs", where it declares "headwater" and "site"'

fresh "the component named cli"
swap "$policy" 'name = "headwater"' 'name = "cli"'
expect 1 "$policy" 'declares the components "cli", "site"'

fresh "no component site"
cut "$policy" "# The file is named for headwater, since the drive's repositories share one"
expect 1 "$policy" 'declares the components "headwater", where it declares'

fresh "headwater without its archive for a Mac"
swap "$policy" '  "headwater-aarch64-darwin.tar.gz",'
expect 1 "$policy" 'the component headwater packs ["headwater-x86_64-linux.tar.gz","headwater-aarch64-linux.tar.gz"], where'

fresh "headwater's archives with no projections"
swap "$policy" 'projections = { "headwater-x86_64-linux.tar.gz" = "file", "headwater-aarch64-linux.tar.gz" = "file", "headwater-aarch64-darwin.tar.gz" = "file" }'
expect 1 "$policy" "the component headwater's projections are {}"

fresh "an output built beside the archives"
printf '\n[build.outputs."headwater.tar.gz"]\ntask = "cli:release"\n' >>"$case/$policy"
expect 1 "$policy" 'and nothing else'

for system in x86_64-linux aarch64-linux aarch64-darwin; do
  fresh "the archive for $system built by cli:build"
  swap "$policy" "task = \"cli:dist-$system\"" 'task = "cli:build"'
  expect 1 "$policy" "headwater-$system.tar.gz by cli:dist-$system"
done

fresh "the prefix headwater-v"
swap "$policy" 'prefix = "v"' 'prefix = "headwater-v"'
expect 1 "$policy" "the component headwater's prefix is \"headwater-v\""

fresh "the site packing site.zip"
swap "$policy" 'outputs = ["headwater-site.tar.gz"]' 'outputs = ["site.zip"]'
expect 1 "$policy" 'the component site packs ["site.zip"], where it packs ["headwater-site.tar.gz"] alone'

fresh "the site's archive projected as npm"
swap "$policy" 'projections = { "headwater-site.tar.gz" = "file" }' 'projections = { "headwater-site.tar.gz" = "npm" }'
expect 1 "$policy" 'the component site projects headwater-site.tar.gz as "npm"'

fresh "the site's prefix v"
swap "$policy" 'prefix = "site-v"' 'prefix = "v"'
expect 1 "$policy" "the component site's prefix is \"v\", not \"site-v\""

fresh "the site's paths without site/**"
swap "$policy" 'paths = ["site/**", ".moon/**", ".prototools"]' 'paths = [".moon/**", ".prototools"]'
expect 1 "$policy" "the component site's paths leave out site/**"

fresh "the site's archive built by site:build"
swap "$policy" 'task = "site:release"' 'task = "site:build"'
expect 1 "$policy" '"headwater-site.tar.gz":{"task":"site:build"}'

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

fresh "the paths without rust-toolchain.toml"
swap "$policy" '  "rust-toolchain.toml",'
expect 1 "$policy" "no path holds rust-toolchain.toml, the toolchain that builds the archives"

fresh "a member tools/extra"
after Cargo.toml '  "plugins/boomdrive",' '  "tools/extra",'
expect 1 "$policy" "no path holds tools/extra, a member of the workspace"

fresh "a flake that reads ./nix/extra.nix"
after flake.nix '      rustVersion = (builtins.fromTOML (builtins.readFile ./.prototools)).rust;' '      extra = import ./nix/extra.nix;'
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

# The signers are main's workflow timber and the pool's workflow sluice,
# and only main's provenance with forge's verdict of each archive counts.
main='https://github.com/boomdrivedev/headwater/.github/workflows/timber.yml@refs/heads/main'
forge='https://github.com/boomdrivedev/headwater/.github/workflows/sluice.yml@refs/heads/main'
fresh "a policy with no [signers.main]"
cut "$policy" '[signers.main]'
expect 1 "$policy" "there is no [signers.main], where it lists $main"

fresh "main listing publish.yml"
swap "$policy" "workflow = \"$main\"" 'workflow = "https://github.com/boomdrivedev/headwater/.github/workflows/publish.yml@refs/heads/main"'
expect 1 "$policy" '[signers.main] lists "https://github.com/boomdrivedev/headwater/.github/workflows/publish.yml@refs/heads/main", where it lists'

fresh "main listing refs/heads/beta"
swap "$policy" "workflow = \"$main\"" 'workflow = "https://github.com/boomdrivedev/headwater/.github/workflows/timber.yml@refs/heads/beta"'
expect 1 "$policy" '[signers.main] lists "https://github.com/boomdrivedev/headwater/.github/workflows/timber.yml@refs/heads/beta", where it lists'

fresh "main claiming provenance alone"
swap "$policy" 'kinds = ["provenance", "promotion"]' 'kinds = ["provenance"]'
expect 1 "$policy" "[signers.main]'s kinds are [\"provenance\"], where they are"

fresh "a policy with no [signers.forge]"
cut "$policy" '[signers.forge]'
expect 1 "$policy" "there is no [signers.forge], where it lists $forge"

fresh "forge listing timber.yml"
swap "$policy" "workflow = \"$forge\"" "workflow = \"$main\""
expect 1 "$policy" "[signers.forge] lists \"$main\", where it lists $forge"

for task in site:release cli:dist-x86_64-linux cli:dist-aarch64-linux cli:dist-aarch64-darwin; do
  fresh "forge's checks without $task"
  swap "$policy" "  \"$task\","
  expect 1 "$policy" "[signers.forge]'s checks leave out $task"
done

fresh "no $workflows/sluice.yml"
rm "$case/$workflows/sluice.yml"
expect 1 "$policy" "[signers.forge] lists $workflows/sluice.yml, which is not in the tree"

fresh "a policy with no [acceptance]"
cut "$policy" '[acceptance]'
expect 1 "$policy" "[acceptance] requires no provenance that main signed"

fresh "an acceptance of laptop's provenance"
swap "$policy" '    "main",' '    "laptop",'
expect 1 "$policy" "[acceptance] requires no provenance that main signed"

for task in site:release cli:dist-x86_64-linux cli:dist-aarch64-linux cli:dist-aarch64-darwin; do
  fresh "an acceptance of no verdict of $task"
  swap "$policy" "  { kind = \"verdict\", check = \"$task\", signers = [" '  { kind = "verdict", check = "site:build", signers = ['
  expect 1 "$policy" "[acceptance] requires no verdict of $task that forge signed"
done

# headwater's GitHub release and the site's Worker follow beta.
fresh "the GitHub release following stable"
swap "$policy" 'channel = "beta"' 'channel = "stable"'
expect 1 "$policy" '[installations.headwater.github] follows "stable", where it follows "beta"'

fresh "no GitHub release"
cut "$policy" '[installations.headwater.github]'
expect 1 "$policy" "there is no [installations.headwater.github]"

fresh "a GitHub release with no asset"
rewrite "$policy" '/assets = \[$/ { sub(/\[$/, "[] }"); print; skip = 1; next } skip { if ($0 == "] }") skip = 0; next } { print }' 'the assets of the release'
expect 1 "$policy" "[installations.headwater.github] holds the assets [], where"

fresh "the Worker deployed from docs"
swap "$policy" 'folder = "site"' 'folder = "docs"'
expect 1 "$policy" "[installations.site.live] deploys no cloudflare_workers target from site"

# The workflows are sluice's pool and timber's one workflow alone.
fresh "a fourth workflow, ci.yml"
printf 'name: ci\non: push\njobs:\n  fast:\n    runs-on: ubuntu-latest\n    steps:\n      - run: moon run :#check-fast\n' >"$case/$workflows/ci.yml"
expect 1 "$workflows/ci.yml" "is a workflow beside sluice.yml, sluice-pr.yml and timber.yml"

fresh "no $workflows/timber.yml"
rm "$case/$workflows/timber.yml"
expect 1 "$policy" "[signers.main] lists $workflows/timber.yml, which is not in the tree"

fresh "no $workflows/sluice-pr.yml"
rm "$case/$workflows/sluice-pr.yml"
expect 1 "$workflows/sluice-pr.yml" "there is none, where headwater's workflows are"

fresh "timber.yml with a step of its own"
after "$workflows/timber.yml" '    steps:' '      - run: timber publish'
expect 1 "$workflows/timber.yml" "holds 2 steps, where its one job holds one step"

fresh "a workflow that installs Nix"
after "$workflows/sluice-pr.yml" '    steps:' '      - uses: cachix/install-nix-action@v31'
expect 1 "$workflows/sluice-pr.yml" "installs Nix or takes a Nix cache"

[ "$status" -ne 0 ] || echo "release-cases: check-release.sh passes the tree and fails each break, naming it, in $cases cases"
exit $status
