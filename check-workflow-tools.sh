#!/bin/sh
# shellcheck disable=SC2016 # awk's program names its own $0.
# root:workflow-tools: each workflow's bun and Biome are the versions that
# devenv.nix asserts of nixpkgs' bun and Biome, since two files that pin
# one tool must not differ (tools-at-their-pinned-versions). Each step of
# any job that uses oven-sh/setup-bun names that bun as its bun-version,
# and each step that uses biomejs/setup-biome names that Biome as its
# version. It reads each workflow line by line as yamlfmt lays it out.
#
# It reads the workflows of the folder `$1` and the devenv.nix `$2`, the
# tree's where it is given none, and nothing else. It writes nothing and
# needs no network, so the gate runs it. It prints each break as one
# line, check-workflow-tools: <what>, exits non-zero where there is one,
# and says what holds otherwise. check-workflow-tools-cases.sh holds it.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
workflows=${1:-$here/.github/workflows}
devenv=${2:-$here/devenv.nix}
tab=$(printf '\t')

# The version that the devenv.nix `$1` asserts of nixpkgs' package `$2`.
pinned() {
  sed -n "s/^[[:space:]]*assert pkgs\\.$2\\.version == \"\\([^\"]*\\)\";[[:space:]]*\$/\\1/p" "$1" | sed -n 1p
}

# Each step of each job of the workflow `$1`, one line each: its line
# number, then each key it sets as a tab and `key=value`, each key of its
# `with` as `with.key=value`, then a tab. A value of more than one line
# is `|`.
steps() {
  awk '
    function indent(s) {
      match(s, /^ */)
      return RLENGTH
    }
    function unquote(v) {
      if (length(v) >= 2 && substr(v, 1, 1) == substr(v, length(v), 1) && substr(v, 1, 1) ~ /["\047]/)
        return substr(v, 2, length(v) - 2)
      return v
    }
    function flush() {
      if (start) print start out "\t"
      start = 0
      out = ""
    }
    BEGIN { list = -1; block = -1; with = -1 }
    /^[[:space:]]*#/ || /^[[:space:]]*$/ { next }
    {
      n = indent($0)
      if (block >= 0) {
        if (n > block) next
        block = -1
      }
      line = substr($0, n + 1)
      if (list >= 0 && (n < list || (n == list && line !~ /^- /))) {
        flush()
        list = -1
      }
      if (list < 0) {
        if (line ~ /^steps:[[:space:]]*$/) list = n
        else if (line ~ /^[^:]*:[[:space:]]*[|>]/) block = n
        next
      }
      if (line ~ /^- /) {
        flush()
        start = NR
        n += 2
        item = n
        with = -1
        line = substr(line, 3)
      }
      if (!start) next
      key = line
      sub(/:.*/, "", key)
      value = ""
      if (line ~ /:[[:space:]]/) {
        value = line
        sub(/^[^:]*:[[:space:]]*/, "", value)
      }
      sub(/[[:space:]]+#.*$/, "", value)
      if (value ~ /^[|>]/) {
        value = "|"
        block = n
      }
      if (n == item) {
        with = (key == "with") ? n : -1
        if (key != "with") out = out "\t" key "=" unquote(value)
      } else if (with >= 0 && n > with) {
        out = out "\twith." key "=" unquote(value)
      }
    }
    END { flush() }
  ' "$1"
}

# The value of the first `key=` that the step `$1` sets for the key `$2`.
field() {
  printf '%s\n' "$1" | tr '\t' '\n' | awk -v key="$2" 'index($0, key "=") == 1 { print substr($0, length(key) + 2); exit }'
}

if [ ! -d "$workflows" ]; then
  echo "check-workflow-tools: $workflows: no such folder of workflows to read"
  exit 1
fi
if [ ! -r "$devenv" ]; then
  echo "check-workflow-tools: $devenv: no such file to read"
  exit 1
fi

bun=$(pinned "$devenv" bun)
biome=$(pinned "$devenv" biome)

# One line for each step of bun or Biome: `held <tool>` where it names the
# pin, else `break <what>`.
read_steps() {
  [ -n "$bun" ] || echo "break devenv.nix asserts no version of pkgs.bun"
  [ -n "$biome" ] || echo "break devenv.nix asserts no version of pkgs.biome"
  for workflow in "$workflows"/*.yml "$workflows"/*.yaml; do
    [ -f "$workflow" ] || continue
    name=.github/workflows/$(basename "$workflow")
    steps "$workflow" | while IFS= read -r step; do
      line=${step%%"$tab"*}
      uses=$(field "$step" uses)
      case $uses in
      oven-sh/setup-bun@*) key=bun-version tool=bun pin=$bun ;;
      biomejs/setup-biome@*) key=version tool=Biome pin=$biome ;;
      *) continue ;;
      esac
      [ -n "$pin" ] || continue
      named=$(field "$step" "with.$key")
      if [ "$named" = "$pin" ]; then
        echo "held $tool"
      elif [ -n "$named" ]; then
        echo "break $name:$line: the step that uses $uses names $tool $named, devenv.nix asserts $tool $pin"
      else
        echo "break $name:$line: the step that uses $uses names no $key, devenv.nix asserts $tool $pin"
      fi
    done
  done
}

said=$(read_steps)
breaks=$(printf '%s\n' "$said" | sed -n 's/^break //p')
if [ -n "$breaks" ]; then
  printf '%s\n' "$breaks" | sed 's/^/check-workflow-tools: /'
  exit 1
fi
buns=$(printf '%s\n' "$said" | grep -c '^held bun$' || true)
biomes=$(printf '%s\n' "$said" | grep -c '^held Biome$' || true)
echo "check-workflow-tools: steps of bun: $buns, each naming bun $bun; steps of Biome: $biomes, each naming Biome $biome; the versions devenv.nix asserts"
