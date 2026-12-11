# M8 — HTTPS document loading

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Status:** Implemented.  
**Date:** 2026-10-14.  
**Scope:** HTTPS startup, navigation and reload, background fetching, request limits and source restrictions. Address bar, Refresh button and history remain M9.

The browser opens remote JSON through the same protocol, engine and native view as local files. An explicit file/HTTPS source controls link resolution and reload. Remote documents cannot navigate to local files. Loading is asynchronous; only a prepared, valid candidate replaces the live document. Failed or stale results preserve the current document and edits.

Limits: 10-second fetch deadline, 2 MiB UTF-8 body, JSON content type, no compression, redirects, URL credentials/fragments or system proxy. TLS certificates and public network destinations are checked, including the actual DNS-resolved connector addresses. One request runs at a time with one replaceable pending request.

Runtime/Taffy identity and selective binding behavior within a document remain unchanged. Successful explicit navigation/reload starts a fresh instance. Networking remains in the browser crate; protocol adds URL syntax validation and the engine still only emits navigation requests.

See [format](../../../JSON_FORMAT.md), [architecture](../../../ARCHITECTURE.md) and [verification](../../../VERIFICATION.md) for the current contracts and automated/native evidence. The broader [M8–M13 roadmap](../../finished/m8-m13-application-features/M8-M13-Roadmap.md) stays active for M9–M13.
