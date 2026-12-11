# Preview notice supplements

These files supplement the locked default Windows GNU Cargo graph. Most packages
ship notice files, which the preview builder copies directly. The six exact
package versions listed in its fallback table omit them from the published crate.

`upstream.json` records exact upstream revision URLs and SHA-256 hashes for the
unaltered AccessKit, clipboard-win and Taffy notice texts. The builder checks the
hashes and each crate's published source revision before using a supplement. The
AccessKit copyright header and Chromium notice are retained together. An unknown
missing package/version fails assembly until its texts are obtained and reviewed.

`mingw-w64/COPYING.MinGW-w64-runtime.txt` is the runtime notice snapshot supplied
by the installed w64devkit GNU environment used for the initial Windows preview.
It is retained verbatim here so rebuilding does not require that local cache.
The archive also includes the installed Rust toolchain's standard-library and
toolchain copyright inventories and their accompanying license texts. Compiler
identity and native imports are recorded in BUILD-INFO.json; the clean-machine
test remains separate from import-table inspection.

No runtime libraries, compiler, fonts or development tools are bundled. This
directory contains notice texts, not new dependency code or a license change.
