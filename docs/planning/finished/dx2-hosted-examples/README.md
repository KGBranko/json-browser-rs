# DX2 showcase examples

**Finished within scope, 11 December 2026.** The [Fold 27 source folder](../../../../examples/showcase/README.md) contains three reusable version-1 JSON documents, shared assets and a [Markdown gallery](../../../../examples/showcase/index.md). The maintainer chose to handle publication separately.

- A conference production board with editable tasks, live totals, filters and saved progress.
- A responsive conference site with a programme, speakers, FAQ and links to the other pages.
- A simulated registration with a conditional workshop, draft recovery, review and confirmation.

## Checks

Tested the working tree based on `07f9279` on Windows 11 Pro x64 with Rust 1.99.0 GNU. The browser implementation is unchanged.

- **Headless.** Built with `cargo build --locked --workspace`. Each document passed `json-browser --validate --assets`. A temporary test rendered the local files with the existing CPU backend, loading the packaged font and artwork. Inspected layouts at 320, 360, 720 and 1000 logical pixels. Kept three WebP stills for the gallery and removed the temporary test. Formatting, Markdown, local links, `git diff --check` and the offline dependency inventory check passed.
- **Native Windows.** Served only the example folder on 127.0.0.1 using a temporary port, `--dev-loopback` and a fresh `JSON_BROWSER_DATA_DIR`. Marking a task done updated the segment and count. Open and Flagged showed the expected rows. An edited title, a seventh task and four completed tasks survived a full restart.
- **Navigation.** Followed Dashboard → Conference → Registration → Dashboard. Program, Speakers and FAQ jumped to their headings. Back restored the menu. The workshop question opened and closed. The image, SVG and font requests succeeded.
- **Registration.** The €120 pass omitted the workshop. The €180 pass exposed it. Spaces left review disabled. Restart restored the details step, Ada Ink and the Type workshop. Review showed €180 and finishing displayed the sample pass. The server received only GET requests for pages and assets.
- **Handoff.** Extracted the static ZIP to a fresh directory, compared all 21 entries byte for byte with their sources and revalidated all three documents there. The archive contains a `json-browser/` folder, including both project licenses and the Manrope license. The separate Windows executable release remains outside this work.

The [repeat instructions](../../../../examples/showcase/README.md#run-locally) are optional. The [public HTTPS check](../../../../examples/showcase/README.md#publish-a-static-copy) applies after deployment. No public host, fresh machine or other operating system was tested in this initial run.

## Public HTTPS follow-up, 11 December 2026

After the maintainer published [the three pages](../../../../examples/showcase/README.md#open-the-live-demos), all three JSON documents and 11 referenced assets returned HTTP 200 without redirects and matched the repository files byte for byte. The [README screenshots](../../../../README.md) show each live URL open in JSON Browser on Windows 11 with a fresh profile. The registration screenshot shows a fictional name entered on the €180 pass. The restart checks above used loopback.

## Artwork provenance

The built-in image generation tool produced the fictional venue image, exported as [hall.jpg](../../../../examples/showcase/assets/hall.jpg). The final prompt was

> Landscape 3:2 editorial photograph of the fictional Halle Nord, a contemporary Vienna design venue. Sculptural folded white concrete roof, a dramatic sawtooth rhythm of pleated planes with light and shadow, tall glass entrance, a monumental vermilion orange staircase and a single dark pine green wall. Two tiny adult visitors for scale in a sunlit plaza. Rich blue sky. Tightly framed, beautiful tactile surfaces, strong diagonals, real architecture magazine photography on film, daylight. No lettering, signage, logos, watermarks or poster graphics.
