{ pkgs, ... }:
{
  # A tracked file no formatter claims and no exclude names fails
  # root:format: a new file type is decided in the change that adds it.
  settings.on-unmatched = "fatal";

  # What no formatter owns, each with its reason.
  settings.excludes = [
    # Markdown: the README, the site's pages and their notes are kept by
    # their writers, and no task reads one for its words or its form
    # (`no-task-reads-markdown`).
    "*.md"
    "*.mdx"
    # Written by devenv and bun in their own layouts.
    "*.lock"
    # Drawn marks; no formatter keeps an SVG stable.
    "*.svg"
    # Lists in gitignore syntax.
    ".gitignore"
    # headwater's two licenses, each license's text as its steward gives
    # it, with MadSwan LLC's copyright line in LICENSE-MIT
    # (each-tool-is-licensed-mit-or-apache-2-0;
    # each-tools-copyright-line-names-madswan-llc).
    "LICENSE-MIT"
    "LICENSE-APACHE"
    # The site's components: Biome formats only an .astro file's
    # frontmatter, and only experimentally; astro check reads them
    # (site:typecheck).
    "site/**/*.astro"
    # A lookup's recorded answers, kept byte for byte as it gave them.
    "crates/headwater-lookups/tests/answers/**"
    # What `headwater capture` prints, kept byte for byte as command:answers
    # writes it, for the tools that read it.
    "answers/**"
    # A refusal table's inputs and answers, kept as written: one is on
    # purpose not TOML, which taplo would refuse.
    "crates/*/tests/cases/**"
    # headwater's events as `weir schema gen` writes them from schema/, laid
    # out by weir's own printer: rustfmt would lay them out again, and
    # store:schema-generated compares them byte for byte with what weir
    # writes (each-stores-events-have-one-schema-and-one-generator).
    "crates/headwater-store/src/events/**"
    # The pool's two workflows, kept as `sluice init actions` writes them:
    # yamlfmt moves the comments that open and close the room for the
    # repository's own steps, and sluice then refuses the workflow.
    ".github/workflows/sluice.yml"
    ".github/workflows/sluice-pr.yml"
    # The answers of cli:dist-cases, which it compares byte for byte with
    # what crates/headwater/dist.sh answers over each case.
    "crates/headwater/dist-cases/*/said.txt"
    # The drawing of the structure: root:lint-structure checks its format with
    # LikeC4's own formatter.
    "*.c4"
    # Build outputs and caches.
    "target/**"
    "crates/headwater/dist/**"
    ".devenv/**"
    ".moon/cache/**"
    "site/node_modules/**"
    "site/dist/**"
    "site/.astro/**"
    "site/headwater-site.tar.gz"
  ];

  # Rust, by the pinned toolchain's rustfmt (devenv.nix).
  programs.rustfmt.enable = true;
  programs.rustfmt.edition = "2021";

  programs.deadnix.enable = true;
  programs.nixfmt.enable = true;
  settings.formatter.deadnix.pipeline = "nix";
  settings.formatter.deadnix.priority = 1;
  settings.formatter.nixfmt.pipeline = "nix";
  settings.formatter.nixfmt.priority = 2;

  # The checks' scripts.
  programs.shellcheck.enable = true;
  programs.shfmt.enable = true;
  programs.shfmt.indent_size = 2;
  settings.formatter.shellcheck.pipeline = "shell";
  settings.formatter.shellcheck.priority = 1;
  settings.formatter.shfmt.pipeline = "shell";
  settings.formatter.shfmt.priority = 2;

  # Biome lays out the site's TypeScript, JavaScript, CSS and JSON by the
  # settings biome.json holds, the ones site:format checks and site:lint
  # lints by, so the two never differ. Biome is the package devenv.nix puts
  # in the shell.
  settings.formatter.biome = {
    command = "${pkgs.biome}/bin/biome";
    options = [
      "format"
      "--write"
      "--no-errors-on-unmatched"
    ];
    # treefmt's * crosses directories: each names every such file under
    # site/, its dependencies and outputs excluded above.
    includes = [
      "biome.json"
      "site/*.ts"
      "site/*.mjs"
      "site/*.css"
      "site/*.json"
      "site/*.jsonc"
      # The Boomdrive plugin's configuration schema.
      "plugins/*.json"
      # headwater's store's schema, each version's events and their shared
      # definitions.
      "schema/**/*.json"
      # The settings of the drawing of the structure.
      "structure/*.json"
    ];
  };

  # .prototools is TOML under a name with no extension.
  programs.taplo.enable = true;
  settings.formatter.taplo.includes = [
    "*.toml"
    ".prototools"
  ];
  programs.yamlfmt.enable = true;
  programs.yamlfmt.settings.formatter = {
    type = "basic";
    retain_line_breaks_single = true;
  };
  settings.formatter.yamlfmt.includes = [
    "*.yml"
    "*.yaml"
  ];
}
