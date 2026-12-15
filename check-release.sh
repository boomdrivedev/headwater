#!/bin/sh
# timber's policy for headwater, .config/timber.toml, declares what timber
# releases of the tree at <root>, the folder of this script unless given:
#   the component  one, named headwater, that packs no output, with no
#                  projection and no build of an output, and the prefix v,
#                  so a version is a name and a tag that a host takes
#                  through Boomdrive's flake
#                  (`a-version-belongs-to-a-declared-component`;
#                  `the-flakes-set-is-each-tool-at-a-release-tag`);
#   its paths      each member of the workspace that Cargo.toml declares,
#                  the workspace's manifest and lock, the flake and its
#                  lock, and each file flake.nix reads by a path relative
#                  to it, lie under a path; and each path is one of those
#                  files, or <d>/** for a top-level folder <d> that holds a
#                  member, so the paths are what the package is built from
#                  and nothing else (`plugins-come-from-the-tools-flake`);
#   the bump       the policy's [version] and cliff.toml's [bump] each give
#                  features_always_bump_minor = true and
#                  breaking_always_bump_major = false, so release-preview
#                  names the version timber's publish names
#                  (`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`);
#   the signer     [signers.main] lists the workflow publish of
#                  boomdrivedev/headwater on refs/heads/main, which the
#                  tree holds, for provenance and promotion, and
#                  [acceptance] requires a provenance that main signed, so
#                  the job that runs timber's action signs each version and
#                  each move it makes, and only its versions count
#                  (`timber-signs-in-a-ci-job-by-its-workflow-identity`).
# It reads the three TOML files as JSON by the nix devenv.nix pins
# (`tools-at-their-pinned-versions`), offline and read-only against a
# dummy store whose store directory is none of the host's, with its
# configuration and caches in a scratch folder of its own, and the JSON by
# jq. It reads flake.nix's `./<path>` names outside its comments, and of
# .github/workflows/publish.yml only whether it is there. Each
# failure is one line, release: <file>: <what>.
set -u
root=${1:-$(cd "$(dirname "$0")" && pwd)}
cd "$root" || {
  echo "release: $root: there is no such folder" >&2
  exit 1
}

policy=.config/timber.toml
workflow=.github/workflows/publish.yml
identity="https://github.com/boomdrivedev/headwater/$workflow@refs/heads/main"
status=0
fail() {
  echo "release: $1: $2" >&2
  status=1
}

scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/headwater-release.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
mkdir "$scratch/conf"
unset NIX_CONFIG NIX_PATH
NIX_CONF_DIR=$scratch/conf
NIX_USER_CONF_FILES=$scratch/conf/nix.conf
XDG_CACHE_HOME=$scratch/cache
XDG_CONFIG_HOME=$scratch/config
XDG_DATA_HOME=$scratch/data
XDG_STATE_HOME=$scratch/state
export NIX_CONF_DIR NIX_USER_CONF_FILES XDG_CACHE_HOME XDG_CONFIG_HOME \
  XDG_DATA_HOME XDG_STATE_HOME

# The TOML file $1 as JSON, into $2; fails naming the file where it is
# missing or cannot be read as TOML, saying $3 of a missing one.
toml() {
  if [ ! -f "$1" ]; then
    fail "$1" "there is none${3:+, $3}"
    return 1
  fi
  if HEADWATER_TOML="$PWD/$1" nix eval --json --offline --read-only --impure \
    --store 'dummy://?store=/headwater-check/store' \
    --extra-experimental-features nix-command \
    --expr 'builtins.fromTOML (builtins.readFile (builtins.getEnv "HEADWATER_TOML"))' \
    >"$2" 2>"$scratch/said"; then
    return 0
  fi
  why=$(sed -n 's/.*while parsing TOML: \(\[error\] \)\{0,1\}//p' "$scratch/said" | head -n 1)
  [ -n "$why" ] || why=$(sed -n 's/^ *error: *//p' "$scratch/said" | sed '/^$/d' | tail -n 1)
  fail "$1" "cannot be read as TOML: ${why:-nix read nothing}"
  return 1
}

# The paths flake.nix reads by a path relative to it, `./<path>`, one a
# line, its comments taken out and its strings kept.
flake_reads() {
  awk '
    BEGIN { q = "\047"; qq = q q }
    {
      line = $0; out = ""; i = 1; n = length(line)
      while (i <= n) {
        c = substr(line, i, 1); two = substr(line, i, 2); three = substr(line, i, 3)
        if (state == "block") {
          if (two == "*/") { state = ""; i += 2 } else i++
          continue
        }
        if (state == "string") {
          out = out c
          if (c == "\\") { out = out substr(line, i + 1, 1); i += 2; continue }
          if (c == "\"") state = ""
          i++
          continue
        }
        if (state == "indented") {
          if (three == qq q || three == qq "$" || three == qq "\\") { out = out three; i += 3; continue }
          if (two == qq) { out = out two; state = ""; i += 2; continue }
          out = out c; i++
          continue
        }
        if (c == "#") break
        if (two == "/*") { state = "block"; i += 2; continue }
        if (c == "\"") { state = "string"; out = out c; i++; continue }
        if (two == qq) { state = "indented"; out = out two; i += 2; continue }
        out = out c; i++
      }
      s = out
      while ((i = index(s, "./")) > 0) {
        before = i > 1 ? substr(s, i - 1, 1) : ""
        rest = substr(s, i + 2)
        if (before !~ /[A-Za-z0-9._\/~+-]/ && match(rest, /^[A-Za-z0-9._+-]+(\/[A-Za-z0-9._+-]+)*/)) {
          print substr(rest, 1, RLENGTH)
          s = substr(rest, RLENGTH + 1)
        } else s = rest
      }
    }
  ' flake.nix | sort -u
}

# What the build reads: the workspace's members, and each file with what
# it is to the build.
known=true
members='[]'
if toml Cargo.toml "$scratch/cargo.json"; then
  members=$(jq -c '[.workspace.members // [] | .[] | sub("^\\./"; "") | sub("/+$"; "")]' "$scratch/cargo.json")
  [ "$members" != '[]' ] || fail Cargo.toml "[workspace] declares no members"
else
  known=false
fi
reads=""
if [ -f flake.nix ]; then
  reads=$(flake_reads)
else
  fail flake.nix "there is none"
  known=false
fi
files=$(printf '%s\n' "$reads" | jq -R -s -c '
  [
    {path: "Cargo.toml", why: "the manifest of the workspace"},
    {path: "Cargo.lock", why: "the lock of the workspace"},
    {path: "flake.nix", why: "the flake that builds the package"},
    {path: "flake.lock", why: "the lock of the flake"}
  ]
  + (split("\n") | map(select(. != "") | {path: ., why: "which flake.nix reads"}))
  | unique_by(.path)')

# The policy's findings, one a line: its component, its paths where what
# the build reads is known, its [version], its signer and its acceptance.
program=$(
  cat <<'EOF'
def folder: if type == "string" and endswith("/**") then .[:-3] else null end;
def tops: $members | map(split("/")[0]) | unique;
def holds_member($m): folder as $d | $d != null and $d != "" and ($m == $d or ($m | startswith($d + "/")));
def holds_file($f): . == $f or (folder as $d | $d != null and $d != "" and ($f | startswith($d + "/")));
def allowed: . as $p | (type == "string") and (
  ($files | any(.path == $p))
  or (folder as $d | $d != null and ($d | test("^[^/]+$")) and (tops | any(. == $d))));
def held($h):
  if ($h.paths | type) != "array" then
    "the component gives no paths, so no member and no file the build reads lies under one"
  else $h.paths as $paths
    | ($members[] | select(. as $m | $paths | any(holds_member($m)) | not)
        | "no path holds \(.), a member of the workspace that Cargo.toml declares"),
      ($files[] | select(.path as $f | $paths | any(holds_file($f)) | not)
        | "no path holds \(.path), \(.why)"),
      ($paths[] | select(allowed | not)
        | "the path \(tojson) holds what the package is not built from: it is none of the files the build reads, and not <d>/** for a top-level folder <d> that holds a member")
  end;
def component:
  (.component // []) as $c
  | if ($c | type) != "array" or ($c | length) == 0 then
      "declares no [[component]], so timber would take the whole tree as one component, repository, under its given rule"
    elif ($c | length) > 1 then
      "declares \($c | length) components, \($c | map(.name | tojson) | join(", ")), where it declares the one component \"headwater\""
    else $c[0] as $h
      | (if $h.name != "headwater" then "the component is named \($h.name | tojson), not \"headwater\"" else empty end),
        (if ($h | has("outputs")) | not then "the component gives no outputs, where it gives outputs = [] and packs none"
         elif $h.outputs != [] then "the component packs the outputs \($h.outputs | tojson), where it packs none: a host takes headwater through Boomdrive's flake at the version's tag"
         else empty end),
        (if $h | has("projections") then "the component has projections, \($h.projections | tojson), where it packs no output to project" else empty end),
        (if ($h | has("prefix")) | not then "the component gives no prefix, where it is \"v\""
         elif $h.prefix != "v" then "the component's prefix is \($h.prefix | tojson), not \"v\"" else empty end),
        (if $known then held($h) else empty end)
    end;
def build:
  if (.build | type) == "object" and (.build | has("outputs")) then
    "[build.outputs] builds \(.build.outputs | tojson), where the component packs no output"
  else empty end;
def bump($table):
  if (.[$table] | type) != "object" then
    "there is no [\($table)], where it gives features_always_bump_minor = true and breaking_always_bump_major = false"
  else .[$table] as $t
    | (["features_always_bump_minor", true], ["breaking_always_bump_major", false]) as [$k, $want]
    | if ($t | has($k)) | not then "[\($table)] gives no \($k), where it gives \($k) = \($want)"
      elif $t[$k] != $want then "[\($table)]'s \($k) is \($t[$k] | tojson), where it is \($want)"
      else empty end
  end;
def signer:
  ((.signers | objects | .main) // null) as $m
  | if ($m | type) != "object" then
      "there is no [signers.main], where it lists \($identity) for provenance and promotion, so timber would sign the publish and the follow as no signer the policy names"
    else
      (if ($m | has("workflow")) | not then "[signers.main] lists no workflow, where it lists \($identity)"
       elif $m.workflow != $identity then "[signers.main] lists \($m.workflow | tojson), where it lists \($identity)"
       elif $workflow_there | not then "[signers.main] lists \($workflow), which is not in the tree"
       else empty end),
      (if ($m.kinds | type) != "array" or ($m.kinds | sort) != ["promotion", "provenance"] then
         "[signers.main]'s kinds are \($m.kinds | tojson), where they are [\"provenance\",\"promotion\"]"
       else empty end)
    end;
def acceptance:
  if [.acceptance | objects | .require | arrays | .[] | objects
      | select(.kind == "provenance" and any(.signers | arrays | .[]; . == "main"))] == [] then
    "[acceptance] requires no provenance that main signed, where it gives require = [{ kind = \"provenance\", signers = [\"main\"] }]"
  else empty end;
if $table == "bump" then bump("bump") else component, build, bump("version"), signer, acceptance end
EOF
)

# Each line of the file $2, the findings of the file $1.
found() {
  while IFS= read -r line; do
    fail "$1" "$line"
  done <"$2"
}

if toml "$policy" "$scratch/policy.json" "so timber would take the whole tree as one component, repository, under its given rule"; then
  there=false
  [ ! -f "$workflow" ] || there=true
  jq -r --argjson members "$members" --argjson files "$files" --argjson known "$known" \
    --arg identity "$identity" --arg workflow "$workflow" --argjson workflow_there "$there" \
    --arg table version "$program" "$scratch/policy.json" >"$scratch/found"
  found "$policy" "$scratch/found"
fi
if toml cliff.toml "$scratch/cliff.json"; then
  jq -r --argjson members '[]' --argjson files '[]' --argjson known false \
    --arg identity '' --arg workflow '' --argjson workflow_there false \
    --arg table bump "$program" "$scratch/cliff.json" >"$scratch/found"
  found cliff.toml "$scratch/found"
fi

[ "$status" -ne 0 ] || {
  named=$(printf '%s\n' "$reads" | sed '/^$/d' | awk 'NR > 1 { printf ", " } { printf "%s", $0 }')
  echo "release: $policy declares headwater as one component that packs no output, with the prefix v and cliff.toml's bump, signed by main, the workflow $workflow on main, whose provenance it requires, over the $(printf '%s' "$members" | jq length) members of the workspace, its manifest and lock, the flake and its lock, and what flake.nix reads: ${named:-nothing}"
}
exit $status
