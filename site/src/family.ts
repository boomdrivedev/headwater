// The family's list as this site draws it. No page answers at eddy's address
// yet, so the theme's header and footer, which read this same list, name eddy
// with no link. It runs as it is imported, before any page is drawn. Once
// eddy's site answers, this file and components/Header.astro go, and
// astro.config.mjs names the theme's header.
import { member } from "@agentplot/site-theme";

member("eddy").site = undefined;
