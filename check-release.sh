#!/bin/sh
# timber's policy for headwater, .config/timber.toml, declares what timber
# releases of the tree at <root>, the folder of this script unless given,
# and the tree's workflows are what releases it:
#   the components two, headwater and site. headwater packs the program's
#                  three archives, headwater-<system>.tar.gz for
#                  x86_64-linux, aarch64-linux and aarch64-darwin, each
#                  projected as a file, and carries the prefix v; site
#                  packs the one output headwater-site.tar.gz, projected
#                  as a file, carries the prefix site-v, and its paths hold
#                  site/** and .prototools, what site:release reads; and
#                  [build.outputs] builds each of headwater's archives by
#                  cli:dist-<system>, headwater-site.tar.gz by
#                  site:release, and nothing else
#                  (`a-version-belongs-to-a-declared-component`;
#                  `every-family-tool-has-a-command-line-for-each-system-and-a-site`;
#                  `a-site-is-a-component-that-timber-publishes-and-applies`);
#   its paths      each member of the workspace that Cargo.toml declares,
#                  the workspace's manifest and lock, the toolchain that
#                  rustup reads, the flake and its
#                  lock, and each file flake.nix reads by a path relative
#                  to it, lie under a path; and each path is one of those
#                  files, or <d>/** for a top-level folder <d> that holds a
#                  member, so the paths are what the archives and the
#                  package are built from and nothing else (`plugins-come-from-the-tools-flake`);
#   the bump       the policy's [version] and cliff.toml's [bump] each give
#                  features_always_bump_minor = true and
#                  breaking_always_bump_major = false, so release-preview
#                  names the version timber's publish names
#                  (`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`);
#   the signers    [signers.main] lists the workflow timber of
#                  boomdrivedev/headwater on refs/heads/main, for
#                  provenance and promotion, and [signers.forge] the
#                  workflow sluice on refs/heads/main, for the verdicts of
#                  site:release and of the three cli:dist-<system>, each a
#                  workflow the tree holds; the rule lists each
#                  with no ref, and headwater's two still end in main's; and
#                  [acceptance] requires a provenance that main signed and
#                  a verdict of each of the four that forge signed, so the
#                  job that runs timber's action signs each version and
#                  each move it makes, and only its versions, with the
#                  pool's build of each archive, count
#                  (`timber-signs-in-a-ci-job-by-its-workflow-identity`);
#   the installations
#                  headwater.github, a github_release whose assets are
#                  headwater's three archives, and site.live, a
#                  cloudflare_workers deploy from site/, each follow beta;
#   the workflows  .github/workflows holds sluice.yml, sluice-pr.yml and
#                  timber.yml and no other file; timber.yml holds one job
#                  of one step, which uses boomdrivedev/timber-action and
#                  runs no command; and no workflow line installs Nix or
#                  takes a Nix cache, since no job of headwater's builds a
#                  Nix package or needs what .prototools cannot pin
#                  (`every-merge-and-each-deploy-runs-one-timber-workflow`;
#                  `a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names`).
# It reads the three TOML files as JSON by the nix devenv.nix pins
# (`tools-at-their-pinned-versions`), offline and read-only against a
# dummy store whose store directory is none of the host's, with its
# configuration and caches in a scratch folder of its own, and the JSON by
# jq. It reads flake.nix's `./<path>` names outside its comments, and the
# workflows line by line, as yamlfmt lays them out. Each failure is one
# line, release: <file>: <what>.
set -u
root=${1:-$(cd "$(dirname "$0")" && pwd)}
cd "$root" || {
  echo "release: $root: there is no such folder" >&2
  exit 1
}

policy=.config/timber.toml
workflows=.github/workflows
main_workflow=$workflows/timber.yml
forge_workflow=$workflows/sluice.yml
main_identity="https://github.com/boomdrivedev/headwater/$main_workflow@refs/heads/main"
forge_identity="https://github.com/boomdrivedev/headwater/$forge_workflow@refs/heads/main"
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
    {path: "rust-toolchain.toml", why: "the toolchain that builds the archives"},
    {path: "flake.nix", why: "the flake that builds the package"},
    {path: "flake.lock", why: "the lock of the flake"}
  ]
  + (split("\n") | map(select(. != "") | {path: ., why: "which flake.nix reads"}))
  | unique_by(.path)')

# The policy's findings, one a line: its component, its paths where what
# the build reads is known, its [version], its signer and its acceptance.
program=$(
  cat <<'EOF'
def systems: ["x86_64-linux", "aarch64-linux", "aarch64-darwin"];
def archives: systems | map("headwater-\(.).tar.gz");
def dists: systems | map("cli:dist-\(.)");
def builds: (systems | map({key: "headwater-\(.).tar.gz", value: "cli:dist-\(.)"}) | from_entries)
  + {"headwater-site.tar.gz": "site:release"};
def signed: dists + ["site:release"];
def sorted: if type == "array" then sort else . end;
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
def headwater($h):
  (if ($h.outputs | sorted) != (archives | sort) then "the component headwater packs \(($h.outputs // []) | tojson), where it packs \(archives | tojson)" else empty end),
  (if $h.projections != (archives | map({key: ., value: "file"}) | from_entries) then "the component headwater's projections are \(($h.projections // {}) | tojson), where each of \(archives | tojson) is a \"file\"" else empty end),
  (if ($h | has("prefix")) | not then "the component headwater gives no prefix, where it is \"v\""
   elif $h.prefix != "v" then "the component headwater's prefix is \($h.prefix | tojson), not \"v\"" else empty end),
  (if $known then held($h) else empty end);
def site($s):
  (if $s.outputs != ["headwater-site.tar.gz"] then "the component site packs \(($s.outputs // []) | tojson), where it packs [\"headwater-site.tar.gz\"] alone" else empty end),
  (if (($s.projections // {}) | .["headwater-site.tar.gz"]) != "file" then "the component site projects headwater-site.tar.gz as \((($s.projections // {}) | .["headwater-site.tar.gz"]) | tojson), where it projects it as a \"file\"" else empty end),
  (if $s.prefix != "site-v" then "the component site's prefix is \($s.prefix | tojson), not \"site-v\"" else empty end),
  (["site/**", ".prototools"][] as $want
   | select((($s.paths // []) | arrays | any(. == $want)) | not)
   | "the component site's paths leave out \($want), which site:release reads");
def component:
  (.component // []) as $c
  | if ($c | type) != "array" or ($c | length) == 0 then
      "declares no [[component]], so timber would take the whole tree as one component, repository, under its given rule"
    elif ($c | map(.name) | sort) != ["headwater", "site"] then
      "declares the components \($c | map(.name | tojson) | join(", ")), where it declares \"headwater\" and \"site\""
    else
      headwater($c | map(select(.name == "headwater"))[0]),
      site($c | map(select(.name == "site"))[0])
    end;
def build:
  ((.build // {}) | objects | .outputs // {}) as $o
  | if ($o | type) != "object" or ($o | map_values(objects | .task)) != builds then
      "[build.outputs] builds \($o | tojson), where it builds \(builds | to_entries | map("\(.key) by \(.value)") | join(", ")) and nothing else"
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
      "there is no [signers.main], where it lists \($main_identity) for provenance and promotion, so timber would sign the publish and the follow as no signer the policy names"
    else
      (if ($m | has("workflow")) | not then "[signers.main] lists no workflow, where it lists \($main_identity)"
       elif $m.workflow != $main_identity then "[signers.main] lists \($m.workflow | tojson), where it lists \($main_identity)"
       elif ($there | any(. == $main_workflow)) | not then "[signers.main] lists \($main_workflow), which is not in the tree"
       else empty end),
      (if ($m.kinds | type) != "array" or ($m.kinds | sort) != ["promotion", "provenance"] then
         "[signers.main]'s kinds are \($m.kinds | tojson), where they are [\"provenance\",\"promotion\"]"
       else empty end)
    end;
def forge:
  ((.signers | objects | .forge) // null) as $f
  | if ($f | type) != "object" then
      "there is no [signers.forge], where it lists \($forge_identity) for the verdicts of \(signed | join(", ")), so no verdict of an archive would count"
    else
      (if $f.workflow != $forge_identity then "[signers.forge] lists \($f.workflow | tojson), where it lists \($forge_identity)"
       elif ($there | any(. == $forge_workflow)) | not then "[signers.forge] lists \($forge_workflow), which is not in the tree"
       else empty end),
      (if $f.kinds != ["verdict"] then "[signers.forge]'s kinds are \($f.kinds | tojson), where they are [\"verdict\"]" else empty end),
      (signed[] | select(. as $check | (($f.checks // []) | arrays | any(. == $check)) | not)
        | "[signers.forge]'s checks leave out \(.)")
    end;
def acceptance:
  [.acceptance | objects | .require | arrays | .[] | objects] as $r
  | (if [$r[] | select(.kind == "provenance" and any(.signers | arrays | .[]; . == "main"))] == [] then
       "[acceptance] requires no provenance that main signed, where it requires main's provenance and forge's verdict of \(signed | join(", "))"
     else empty end),
    (signed[] | select(. as $check | [$r[] | select(.kind == "verdict" and .check == $check and any(.signers | arrays | .[]; . == "forge"))] == [])
      | "[acceptance] requires no verdict of \(.) that forge signed, where it requires main's provenance and forge's verdict of \(signed | join(", "))");
def installations:
  (.installations // {}) as $i
  | (($i.headwater // {}).github // null) as $g
  | (($i.site // {}).live // null) as $l
  | (if ($g | type) != "object" then "there is no [installations.headwater.github], where headwater's GitHub release follows beta"
     else
       (if $g.channel != "beta" then "[installations.headwater.github] follows \($g.channel | tojson), where it follows \"beta\"" else empty end),
       (if (($g.target // {}) | has("github_release")) | not then "[installations.headwater.github] has no github_release target"
        elif ($g.target.github_release.assets | sorted) != (archives | sort) then "[installations.headwater.github] holds the assets \(($g.target.github_release.assets // []) | tojson), where it holds \(archives | tojson)"
        else empty end)
     end),
    (if ($l | type) != "object" then "there is no [installations.site.live], where the site's Worker follows beta"
     else
       (if $l.channel != "beta" then "[installations.site.live] follows \($l.channel | tojson), where it follows \"beta\"" else empty end),
       (if (($l.target // {}).cloudflare_workers.folder) != "site" then "[installations.site.live] deploys no cloudflare_workers target from site" else empty end)
     end);
if $table == "bump" then bump("bump") else component, build, bump("version"), signer, forge, acceptance, installations end
EOF
)

# Each line of the file $2, the findings of the file $1.
found() {
  while IFS= read -r line; do
    fail "$1" "$line"
  done <"$2"
}

# The workflow files the tree holds, as a JSON list of their paths.
there=$(for file in "$workflows"/* "$workflows"/.[!.]*; do
  [ -f "$file" ] && printf '%s\n' "$file"
done | jq -R -s -c 'split("\n") | map(select(. != ""))')

if toml "$policy" "$scratch/policy.json" "so timber would take the whole tree as one component, repository, under its given rule"; then
  jq -r --argjson members "$members" --argjson files "$files" --argjson known "$known" \
    --arg main_identity "$main_identity" --arg main_workflow "$main_workflow" \
    --arg forge_identity "$forge_identity" --arg forge_workflow "$forge_workflow" \
    --argjson there "$there" --arg table version "$program" "$scratch/policy.json" >"$scratch/found"
  found "$policy" "$scratch/found"
fi
if toml cliff.toml "$scratch/cliff.json"; then
  jq -r --argjson members '[]' --argjson files '[]' --argjson known false \
    --arg main_identity '' --arg main_workflow '' --arg forge_identity '' --arg forge_workflow '' \
    --argjson there '[]' --arg table bump "$program" "$scratch/cliff.json" >"$scratch/found"
  found cliff.toml "$scratch/found"
fi

# The workflows: sluice's pool and timber's one workflow, and no other.
for file in $(printf '%s' "$there" | jq -r '.[]'); do
  case $file in
  "$workflows/sluice.yml" | "$workflows/sluice-pr.yml" | "$workflows/timber.yml") ;;
  *) fail "$file" "is a workflow beside sluice.yml, sluice-pr.yml and timber.yml, which alone run headwater's pool and timber" ;;
  esac
done
for name in sluice.yml sluice-pr.yml timber.yml; do
  [ -f "$workflows/$name" ] ||
    fail "$workflows/$name" "there is none, where headwater's workflows are sluice.yml, sluice-pr.yml and timber.yml"
done
if [ -f "$main_workflow" ]; then
  # The jobs, each a key two spaces in under `jobs:`, and the steps, each
  # an item of a job's `steps:`.
  jobs=$(awk '/^jobs:/ { on = 1; next } on && /^[^ #]/ { on = 0 } on && /^  [A-Za-z0-9_-]+:/ { print $1 }' "$main_workflow" | tr -d ':' | tr '\n' ' ')
  jobs=${jobs% }
  [ "$(printf '%s\n' "$jobs" | wc -w | tr -d ' ')" = 1 ] ||
    fail "$main_workflow" "holds the jobs ${jobs:-none}, where it holds one job"
  steps=$(grep -c '^      - ' "$main_workflow" || true)
  [ "$steps" = 1 ] ||
    fail "$main_workflow" "holds $steps steps, where its one job holds one step"
  grep -q '^      - uses: boomdrivedev/timber-action@' "$main_workflow" ||
    fail "$main_workflow" "its step uses no boomdrivedev/timber-action"
  if grep -q '^ *\(- \)\{0,1\}run:' "$main_workflow"; then
    fail "$main_workflow" "a step runs a command of its own, where its one step is timber's action"
  fi
fi
for file in $(printf '%s' "$there" | jq -r '.[]'); do
  if grep -v '^ *#' "$file" | grep -q -e 'install-nix' -e 'cachix/'; then
    fail "$file" "installs Nix or takes a Nix cache, where no job of headwater's builds a Nix package"
  fi
done

[ "$status" -ne 0 ] || {
  named=$(printf '%s\n' "$reads" | sed '/^$/d' | awk 'NR > 1 { printf ", " } { printf "%s", $0 }')
  echo "release: $policy declares headwater, of its archives for x86_64-linux, aarch64-linux and aarch64-darwin, each by its cli:dist task, with the prefix v and cliff.toml's bump, over the $(printf '%s' "$members" | jq length) members of the workspace, its manifest, lock and toolchain, the flake and its lock, and what flake.nix reads: ${named:-nothing}; and site, of headwater-site.tar.gz by site:release; signed by main, $main_workflow on main, and forge, $forge_workflow on main, whose provenance and verdict of each archive it requires; headwater's GitHub release, which holds its three archives, and the site's Worker follow beta; and $workflows holds sluice.yml, sluice-pr.yml and timber.yml alone, timber.yml one job of one step"
}
exit $status
