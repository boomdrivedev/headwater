#!/bin/sh
# root:commits' cases: check-commits.sh over a scratch git repository of
# its own for each case, with the tree's .versionrc and a history of
# planted commits (`wrong-input-is-one-table-of-cases-for-each-input`).
# A history that is conventional since the newest release tag passes, and
# a commit that is not, in the range, fails and is named. Each message
# that root:commits fails, the hook's command refuses too, since both run
# the shell's convco with --config .versionrc. Each failure is one line,
# commits-cases: <case>: <what>, with what check-commits.sh said beneath
# it.
set -u
here=$(cd "$(dirname "$0")" && pwd)

scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/headwater-commits-cases.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

# Each case's git reads no configuration of the host's, so no signing,
# hook or default branch of the user's reaches it.
GIT_CONFIG_NOSYSTEM=1
GIT_CONFIG_GLOBAL=/dev/null
export GIT_CONFIG_NOSYSTEM GIT_CONFIG_GLOBAL

status=0
cases=0
fail() {
  echo "commits-cases: $name: $1" >&2
  status=1
}

g() {
  git -C "$case" -c user.name=cases -c user.email=cases@example.invalid "$@"
}

# A new case, named $1: an empty git repository of its own, on main, with
# a copy of the tree's .versionrc that no commit holds.
fresh() {
  name=$1
  cases=$((cases + 1))
  case=$scratch/$cases
  mkdir -p "$case"
  git init -q -b main "$case"
  cp "$here/.versionrc" "$case/.versionrc"
}

# A commit with the message $1, which changes a file of its own.
commit() {
  echo "$1" >"$case/file"
  g add file
  g commit -q -m "$1"
}

# The hook's command over the message $1: it refuses it.
hook_refuses() {
  if (cd "$case" && printf '%s\n' "$1" | convco check --from-stdin --config .versionrc >/dev/null 2>&1); then
    fail "the hook's command passes \"$1\", which root:commits fails"
  fi
}

# check-commits.sh in the case: it exits $1, and where that is 1, it names
# the commit whose subject is $2.
expect() {
  (cd "$case" && sh "$here/check-commits.sh") >"$case.said" 2>&1
  exit=$?
  if [ "$exit" -ne "$1" ]; then
    fail "check-commits.sh exits $exit, not $1:"
    sed 's/^/  /' "$case.said" >&2
    return
  fi
  if [ "$1" -ne 0 ]; then
    grep '^FAIL' "$case.said" | grep -qF -- "$2" || {
      fail "check-commits.sh names no commit \"$2\":"
      sed 's/^/  /' "$case.said" >&2
    }
    hook_refuses "$2"
  fi
}

fresh "a conventional history since the newest release tag"
commit "feat: a first"
g tag v0.1.0
commit "fix(core): a second"
commit "docs(adr, architecture): a scope that names two parts"
expect 0

fresh "a commit that is not conventional since the newest release tag"
commit "feat: a first"
g tag v0.1.0
commit "made a change"
commit "fix: a third"
expect 1 "made a change"

fresh "a commit that is not conventional before the newest release tag"
commit "made a change"
commit "feat: a first"
g tag v0.1.0
commit "fix: a third"
expect 0

fresh "the newest release tag by version, not by date"
commit "feat: a first"
g tag v0.10.0
commit "made a change"
g tag v0.9.0
commit "fix: a third"
expect 1 "made a change"

fresh "a tag that is not a release tag"
commit "feat: a first"
g tag v0.1.0
commit "made a change"
g tag v0.2.0-rc.1
commit "fix: a third"
expect 1 "made a change"

fresh "no release tag"
commit "made a change"
commit "feat: a first"
expect 1 "made a change"

fresh "a scope that .versionrc refuses"
commit "feat: a first"
g tag v0.1.0
commit "fix(two words): a second"
expect 1 "fix(two words): a second"

fresh "a message that git revert wrote"
commit "feat: a first"
g tag v0.1.0
commit "fix: a second"
g revert --no-edit HEAD >/dev/null
expect 1 'Revert "fix: a second"'

fresh "a merge commit that is not conventional"
commit "feat: a first"
g tag v0.1.0
g checkout -q -b side
commit "fix: on the side"
g checkout -q main
echo other >"$case/other"
g add other
g commit -q -m "feat: on main"
g merge -q --no-ff -m "Merge branch side" side
expect 0

if [ "$status" -eq 0 ]; then
  echo "commits-cases: $cases cases hold"
fi
exit "$status"
