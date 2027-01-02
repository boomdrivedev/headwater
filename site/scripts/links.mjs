// The built pages' links (site:links): no file of dist/ holds an address of
// the family's old sites, at github.io under boomdrivedev or agentplot
// (a-family-site-links-another-only-at-site-themes-address-for-it), nor
// eddy's, where no page answers yet (src/family.ts). It asks no address: it reads
// what `astro build` wrote, so it sees the links that site-theme draws in the
// header and the footer as well as a page's own.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";

const dist = resolve(import.meta.dirname, "../dist");
const old = /\b(?:(?:boomdrivedev|agentplot)\.github\.io|eddy\.boomdrive\.dev)[^\s"'<>)\\]*/gi;

const files = existsSync(dist)
  ? readdirSync(dist, { recursive: true, withFileTypes: true })
      .filter((entry) => entry.isFile())
      .map((entry) => join(entry.parentPath, entry.name))
  : [];
const pages = files.filter((file) => file.endsWith(".html")).length;
if (pages === 0) {
  console.error(`links: ${dist} holds no page: moon run site:build`);
  process.exit(1);
}

const problems = files.flatMap((file) =>
  [...new Set(readFileSync(file, "latin1").match(old))].map(
    (address) => `links: ${relative(dist, file)}: ${address}`,
  ),
);
if (problems.length > 0) {
  for (const problem of problems) console.error(problem);
  console.error(
    "links: a tool's site is at its own name, the old design books are gone, and eddy's site does not answer yet",
  );
  process.exit(1);
}
console.log(`links: ${pages} pages hold no address that is gone or not there yet`);
