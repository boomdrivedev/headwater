// The site, built by Astro with Starlight for the root of its own name,
// https://headwater.boomdrive.dev, the custom domain of its Worker
// (each-tools-site-is-served-at-its-own-name-under-boomdrive-dev). timber
// publishes it as the component site and deploys it there
// (.config/timber.toml; wrangler.jsonc).
import { defineConfig } from "astro/config";
import starlight from "@astrojs/starlight";
import starlightLinksValidator from "starlight-links-validator";

export default defineConfig({
  site: "https://headwater.boomdrive.dev",
  integrations: [
    starlight({
      title: "headwater",
      description: "Every release newer than what your repository pins, in upstream’s own words.",
      logo: {
        light: "./src/assets/mark-light.svg",
        dark: "./src/assets/mark-dark.svg",
        alt: "headwater",
      },
      favicon: "/favicon.svg",
      // The family's header, status banner and footer from
      // @agentplot/site-theme, which find headwater by the title above, the
      // header by way of a component that leaves eddy without a link; the
      // start page's hero, with the animated diagram, where every other page
      // keeps Starlight's.
      components: {
        Header: "./src/components/Header.astro",
        Banner: "@agentplot/site-theme/starlight/Banner.astro",
        Footer: "@agentplot/site-theme/starlight/Footer.astro",
        Hero: "./src/components/Hero.astro",
      },
      // The family's type, layout and accent, then the diagrams' palette.
      customCss: ["@agentplot/site-theme/starlight.css", "./src/styles/diagrams.css"],
      social: [
        { icon: "github", label: "GitHub", href: "https://github.com/boomdrivedev/headwater" },
      ],
      editLink: { baseUrl: "https://github.com/boomdrivedev/headwater/edit/main/site/" },
      plugins: [starlightLinksValidator()],
      sidebar: [
        { label: "Start", link: "/" },
        { label: "How it works", link: "/how-it-works/" },
        { label: "How it fits", link: "/how-it-fits/" },
        { label: "Design", link: "/design/" },
        { label: "Roadmap", link: "/roadmap/" },
      ],
    }),
  ],
});
