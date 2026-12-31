# ECSpect catalogue website architecture

The catalogue lets readers inspect schema mappings and their sources without running the native exporter. It renders a reviewed ECSpect export as a static site.

## From schema to page

The native exporter takes a schema snapshot and its matching audit. It writes
the catalogue inputs to the directory selected by `ECSPECT_SITE_EXPORT`.
The site reads those inputs, builds the pages and exposes navigation through
the [schema browser](SCHEMA-BROWSER.md). The [Astro configuration](astro.config.mjs)
and [page source](src/) define how the catalogue is displayed.

## Ownership and publication

The Nickel files own the schema. Correct a mapping there, run the audit again
and regenerate the export. An audit for a different snapshot cannot qualify
the new output. The site build uses the dependencies in the
[package lock](package-lock.json). Keep the previous qualified site available
until the replacement has passed the [publication checks](PUBLISHING.md).
