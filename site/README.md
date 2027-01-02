# The site

headwater's site at https://headwater.boomdrive.dev, an
[Astro](https://astro.build) site with [Starlight](https://starlight.astro.build).
It is the component `site` of timber's policy: each gate builds its
archive, `moon run site:release`, on sluice's pool, off since 28 December
2026 until a Sluice that gives the new address of moon's plugins runs in
GitHub's jobs, and timber deploys
each version that beta takes to its Worker, `headwater-site`, which
`wrangler.jsonc` names (`.config/timber.toml`).

```sh
devenv shell -- site-dev                      # http://localhost:4321/
devenv shell -- moon run site:build           # dist/, with every internal link checked
devenv shell -- moon run site:links           # no built page holds an old address, or eddy's
devenv shell -- bash -c 'cd site && bun run shots <dir>'   # screenshots, after a build
```

## Where the pages live

`src/content/docs/`, one file per page, in the sidebar `astro.config.mjs`
lists: the start page (`index.mdx`), how it works, how it fits, the design
and the roadmap.

## The look and the diagrams

The family's header, footer and diagram are `@agentplot/site-theme`'s,
installed from GitHub by the commit that `package.json` names. Its family
list gives each site's address in the header and the footer, where eddy,
whose site does not answer yet, is named with no link (`src/family.ts`).

| file | what |
|---|---|
| `src/styles/diagrams.css` | the diagrams' palette, the only colours a diagram draws with: the family's tokens, headwater's accent, `--ap-accent`, and the theme's warning colour, `--ap-warn`, for an advisory |
| `src/diagrams/loop.ts` | the diagrams' animation: one CSS keyframe loop per drawing, a still frame for reduced motion, every class scoped to its drawing |
| `src/diagrams/hero.ts` | the start page: the pin decides what is new, each release inside or outside its declared range |
| `src/diagrams/ranges.ts` | how it works: inside the range only the lockfile moves, outside it the manifest does, and both are reported |
| `src/diagrams/tiers.ts` | how it works: a scan reaches only the sources of tiers that are due |
| `src/diagrams/advisory.ts` | how it works: an advisory stays beside the releases while it names the pin |
| `src/diagrams/surfaces.ts` | how it fits: one core, every surface, alone or feeding an inbox |
| `src/components/Batches.astro` | how it works, on a canvas: each dependency asked where the repository asks, its package manager first |
| `src/components/Figure.astro` | a diagram drawn wide and tall, the tall one on a phone |
| `scripts/links.mjs` | fails on a built page that holds an old address, at `github.io` under boomdrivedev or agentplot, or eddy's, where no page answers yet |
| `scripts/shots.mjs` | screenshots of every page at 1280 and 390 pixels in both themes, each diagram's still, and frames of each loop |

Each diagram makes one claim, and its motion is the mechanism the claim
names. A reader who asks for less motion sees one still frame that makes
the claim alone. Change a drawing in its own file; the wide and tall
layouts share one timeline.
