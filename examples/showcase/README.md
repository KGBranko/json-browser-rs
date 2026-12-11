# Fold 27

Three linked JSON pages for a fictional design conference in Vienna. [See the rendered previews](index.md). Each JSON file is the complete, editable source of its page. The pages share a font and artwork and run without a backend.

## Open the live demos

Copy any URL below. In [JSON Browser](../../README.md#setup), press **Ctrl+L**, paste the URL and press **Enter**. In a regular web browser the links show the JSON source.

- **Production dashboard** · <https://2doworx.com/json-browser/dashboard.json>
- **Conference site** · <https://2doworx.com/json-browser/conference.json>
- **Registration form** · <https://2doworx.com/json-browser/registration.json>

The pages link to each other. Your tasks and registration draft stay on this device. Reopen the same URL to resume. A local copy has its own saved state.

## Run locally

Follow the [source setup](../../README.md#setup). Run one command at a time from the repository root. Close the window before launching another command, or follow the links inside the pages.

```sh
cargo run --locked -p json-browser -- examples/showcase/dashboard.json
```

| Page source | Try this on a fresh copy |
| --- | --- |
| [Dashboard](dashboard.json) | Mark the poster proof **Done**. The count rises from three to four and the first segment turns green. Choose **Open** to hide it. Edit a task or add one, close and reopen. The tasks survive and the filter resets. |
| [Conference](conference.json) | Follow **Conference**, then **Program**. Use **Back** and try **Speakers** and **FAQ**. Expand a question, narrow the window to stack the columns, then follow **Register**. |
| [Registration](registration.json) | Choose €180 to reveal the workshop field. A blank name disables **Review pass**. Enter a fictional name and choose **Type**. Restart on this page to recover the draft. Review and finish the simulation. The €120 pass skips the workshop. |

Use the direct launch command below to return to a draft. The example stores the current step, pass, workshop and badge name locally. **Finish demo** makes no booking or payment. **Start over** clears this sample pass. Each page has its own saved state, so registering leaves the production board unchanged.

```sh
cargo run --locked -p json-browser -- examples/showcase/registration.json
```

## Make a copy

Copy the three JSON files and the entire `assets/` directory together. Leave their relative paths intact. Rename the event, change a speaker in `conference.json` or change the initial tasks in `dashboard.json`. Set the palette in each document's `colors` object. The files in `previews/` are still images for the gallery. The applications do not load them.

For example, after copying this folder to `my-event/` in the repository root, check the page and use automatic reload while you edit.

```sh
cargo run --locked -p json-browser -- --validate --assets my-event/conference.json
cargo run --locked -p json-browser -- --watch my-event/conference.json
```

Opening another document ends watch mode. A different file path or hosted origin and path gives the page separate storage. Use a fresh copy when experimenting with saved defaults. See the [format reference](../../docs/JSON_FORMAT.md).

## Publish a static copy

1. Copy the three JSON files, `assets/` and the project's license files under one public HTTPS directory, for example `/json-browser/`. Keep the filenames and capitalization. The native browser loads images and fonts from the same origin. No server-side logic is required.
2. To show previews to visitors in a conventional browser, publish [the gallery](index.md) through your site's Markdown renderer or CMS and include `previews/`. Set the page URL to the directory above so its relative links resolve. On a plain file server, link to the JSON files and preview images directly. Uploading Markdown alone does not create a web landing page.
3. Serve direct HTTP 200 responses with **no redirects or HTTP content compression**. Serve JSON as UTF-8 `application/json`, SVG as `image/svg+xml`, the photograph as `image/jpeg`, Manrope as `font/ttf` and preview images as `image/webp`. Retain the font license. Check that the host or CDN respects those settings.
4. Paste the final dashboard URL into JSON Browser. Follow the links and repeat the checks above. Confirm the venue photo, lettering, illustrations and ticket artwork appear. Test the public host separately from localhost.

For a local rehearsal, run `python -m http.server 8080 --bind 127.0.0.1 --directory examples/showcase` from the repository root. In a second terminal at the root, run the following command. Press Ctrl+C in the server terminal when finished.

```sh
cargo run --locked -p json-browser -- --dev-loopback http://127.0.0.1:8080/dashboard.json
```

## Assets and reuse

The JSON and original SVG artwork follow the project's [MIT](../../LICENSE-MIT) or [Apache 2.0](../../LICENSE-APACHE) terms. The unmodified [Manrope variable font](https://github.com/google/fonts/tree/main/ofl/manrope) is supplied with its [SIL Open Font License](assets/OFL.txt). Keep both together when copying the folder.

The venue, people, schedule and prices are fictional. The [venue image](assets/hall.jpg) is an original AI-generated illustration of the fictional hall. The previews were rendered directly from the JSON with JSON Browser's CPU renderer, without browser controls.
