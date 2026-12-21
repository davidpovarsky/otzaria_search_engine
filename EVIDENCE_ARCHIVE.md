# Evidence archive

This repository holds product code, tests and real documentation only.
Agent evidence, validation captures, QA run outputs and logs are stored outside the code repository.

| | |
|---|---|
| Enforcement date | 2026-12-21 |
| Branch | `sqc/engine-maktabah-20261213-4af3` |
| Parent commit | `31d7b34401115dc0f0fae2c4eb446caccead82c3` |
| Files offloaded | 32 (215,497 bytes) |
| Server archive | `/mnt/development/projects/agent-evidence/repo-offload-20261221/otzaria_search_engine/sqc__engine-maktabah-20261213-4af3/evidence.tar.zst` |
| Archive SHA256 | `74a73df9feb3f983ad7c066d23686b4eff60eec50454bea4fb48c2fa6a862e53` |
| Manifest | `/mnt/development/projects/agent-evidence/repo-offload-20261221/otzaria_search_engine/sqc__engine-maktabah-20261213-4af3/MANIFEST.tsv` |

Restore any offloaded file: `git checkout 31d7b34401115dc0f0fae2c4eb446caccead82c3 -- <path>` (history is unchanged), or extract the archive.

Files referenced by code, scripts, CI workflows, Xcode/SPM/build manifests or agent instructions,
team docs (`ai-team`), license/provenance files, top-level guides and every path that exists in the
upstream project are kept in place.

New evidence and logs: write them to `/mnt/development/projects/agent-evidence/otzaria_search_engine/<task>/` or to the
untracked `.reports/` folder of your worktree, and reference them from Asana by path and SHA256.
`.gitignore` and `.github/workflows/evidence-hygiene-guard.yml` (on both `pull_request` and `push`) enforce this.

See [`CODE_ATLAS.md`](CODE_ATLAS.md) and `.github/code-atlas/current/` for the live repository catalog.
