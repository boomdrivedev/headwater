# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. The design's decision numbers are in brackets.
Each command runs from the root of the place, as written. A comment in
the workflow, a script, `moon.yml` or `.config/timber.toml` says its
point, and names a rule only as a claim in Boom, by the claim's name
(`a-code-comment-says-its-point-or-names-a-claim`). No site page says
how headwater itself is released, so no page of the site changes.

## 1. The workflow, its signer and their check

- [ ] 1.1 Write `.github/workflows/publish.yml` as design decision 1
  gives it: `name: publish`, on a push to `main`, `permissions:
  contents: read`, and one job `publish` on `ubuntu-latest`, granted
  `contents: write`, `id-token: write` and `packages: write`, in the
  concurrency group `timber-publish` with `cancel-in-progress: false`,
  whose one step is `uses: boomdrivedev/timber-action@v1` with
  `registry: ${{ vars.TIMBER_REGISTRY }}` and
  `drive: ${{ vars.TIMBER_DRIVE }}` [1]. Its head comment says what the
  action does at a push, names
  `mains-ci-job-runs-timber-follow-after-its-publish`,
  `timbers-action-is-a-github-marketplace-action` and
  `timber-signs-in-a-ci-job-by-its-workflow-identity`, and says why the
  job holds no other step; the comments above its permissions and its
  concurrency say what each is for. Check:
  `devenv shell -- treefmt --ci .github/workflows/publish.yml` exits 0,
  and `grep -c 'uses:' .github/workflows/publish.yml` prints `1`.
- [ ] 1.2 `.config/timber.toml` adds `[signers.main]` and
  `[acceptance]` as design decisions 2 and 3 give them, each with a
  comment above it, and its head comment says that the workflow
  `publish` publishes each landing and then follows it, in place of
  saying that main's job will add the signer [2, 3]. Check:
  `devenv shell -- treefmt --ci .config/timber.toml` exits 0.
- [ ] 1.3 `check-release.sh` holds the requirement "timber's policy
  names main's workflow as its signer", as design decision 4 says: it
  fails with one line `release: .config/timber.toml: <what>` for a
  missing `[signers.main]`, an identity other than decision 2's, kinds
  other than `provenance` and `promotion`, a workflow it lists that is
  not in the tree, and an `[acceptance]` that requires no provenance by
  `main`; its line on a pass names the signer; its head comment says
  what it holds. The root's `moon.yml` adds
  `/.github/workflows/publish.yml` to the inputs of `release` and
  `release-cases`, and their comments say so [4]. Check:
  `devenv shell -- treefmt --ci check-release.sh moon.yml` exits 0, and
  `devenv shell -- moon run root:release` passes.
- [ ] 1.4 `check-release-cases.sh` copies `.github/workflows/publish.yml`
  into each case beside the four files, and adds the cases of the
  scenarios "A signer that is not main's workflow" and "An acceptance
  that does not require main's provenance": no `[signers.main]`;
  `main` listing `ci.yml`; `main` listing `refs/heads/beta`; `main` with
  `kinds = ["provenance"]`; no `.github/workflows/publish.yml`; no
  `[acceptance]`; and an `[acceptance]` that requires a provenance by
  `laptop` [4]. Check:
  `devenv shell -- treefmt --ci check-release-cases.sh` exits 0, and
  `devenv shell -- moon run root:release-cases` passes.

## 2. The pages and the record

- [ ] 2.1 `.github/workflows/ci.yml`'s head comment says that
  `publish.yml` runs timber's publish of each landing, and that `ci.yml`
  releases nothing. Check:
  `devenv shell -- treefmt --ci .github/workflows/ci.yml` exits 0.
- [ ] 2.2 `CLAUDE.md`'s "Releases" section says that the workflow
  `publish` publishes each landing of `main` and follows it by the one
  step `boomdrivedev/timber-action@v1`, signed as `main`, which the
  policy lists and `root:release` holds, and no longer says that nothing
  publishes headwater. Check:
  `git grep -n 'publish.yml' -- CLAUDE.md` prints a line of the
  section, and the section is read by hand, since no task reads
  Markdown (`no-task-reads-markdown`).
- [ ] 2.3 Write
  `docs/adr/0019-headwater-publishes-each-landing-by-timbers-action.md`,
  a MADR record in the form of record 0018: `number: 19`, the title
  "headwater publishes each landing by timber's action",
  `status: proposed`, the date, and as decision-makers this change's
  design and its code stage. Its context quotes the words of
  proposal.md's Why; its outcome is design decisions 1 to 4, each with
  the paths not taken. Check: `head -4 docs/adr/0019-*.md` shows
  `number: 19`, the title and `status: proposed`, and the record is read
  by hand.
- [ ] 2.4 Validate and archive the change. Check:
  `devenv shell -- openspec validate headwater-releases-through-timbers-action --strict`
  exits 0, then `devenv shell -- openspec archive headwater-releases-through-timbers-action --yes`
  folds the delta into `openspec/specs/versioning/spec.md`, and
  `devenv shell -- moon run root:format root:release root:release-cases`
  passes.
