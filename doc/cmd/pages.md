
npm run build:pages
npm run preview:pages

The GitHub Pages source lives in [`pages/`](../../pages/README.md). The build writes `pages-dist/`; the [Publish website workflow](../../.github/workflows/pages.yml) deploys it after a `main` push that changes `pages/**` or a manual workflow run. Editing the source and building locally does not change the live site. Check the four site routes at desktop and narrow widths before publishing.
