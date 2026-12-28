# Project files

A .voltspace file is a restricted uncompressed ustar container, version 1. Read it through voltspace_project::archive::Bundle. The file is limited to 8 MiB. Exactly four JSON files occur in order.

| Path | Maximum | Content |
| --- | --- | --- |
| manifest.json | 4096 bytes | Container and project versions, lengths and BLAKE3 hashes |
| project.json | 1 MiB | Schema 5, circuit, layouts, components, wiring, instruments |
| resources/session.json | 2 MiB | Analysis plan, thermal links, digital stimuli, zoom and workbook |
| resources/results.json | 4 MiB | Archived measurements and traces |

Inspect with `tar -tf sample.voltspace`. Generic repacking can change canonical headers. Reject unknown paths and links. Verify resources before interpreting their IDs. An integrity check cannot authenticate an author. Never execute embedded programs. Keep the original file when migrating JSON projects from versions 1 to 5.
