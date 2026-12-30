# Amai project-role closeout — 2026-12-30

## Scope and result

This record prepares the release of the sole active H0 account from project `amai`. It is **not** a declaration that Amai or Stage B is complete. Permanent H0–H3 role identities, project history, task records and future work remain intact. The closeout records unfinished work rather than forcing it into a completed state.

The authoritative Core closeout inventory was checked on 2026-12-30. The final pre-record audit found 3 repository groups, 54 registered worktrees, 54 inspected worktrees, 17 local branches, zero stashes, and no remaining Git inventory debt. The remaining server debt at that point was only the missing `PROJECT-CLOSEOUT.json`.

## Preserved Git work

The canonical repository's reviewed working-tree snapshot is committed as:

- Branch: `closeout/amai-preservation-20261230`
- Commit: `039041fd2146d0de39aedb0e9d356509d1dae203`

Eight additional dirty worktree snapshots were committed and pushed to the existing approved remote:

| Branch | Commit |
|---|---|
| `closeout/amai-wt-6ddcacbf` | `7f77e98e789ce6663af08933b40bb69a85e00668` |
| `closeout/amai-wt-50f26b9b` | `5542885fee257d377b3b87723c71d08b2a54e3a8` |
| `closeout/amai-wt-bf69586a` | `1b9ec3a96b2690e421d75c664fb068f9abfe541e` |
| `closeout/amai-wt-0ce3c7f1` | `ce64376ac932570c40c53a0fa05b0e7a40c1b035` |
| `closeout/amai-wt-5f81fc9a` | `c37c0da0bc095954669613e73f7fbff970f84ece` |
| `closeout/amai-wt-5533a45c` | `758dc7b9479d1bdef5f088f00bd2e99d1f9ac782` |
| `closeout/amai-wt-574b8f1c` | `33dbe1bf69b134341659021b18699e19df43f454` |
| `closeout/amai-workbench-graphblas-eval` | `493c1c882a8921964a3ddec81371d20ccca152c8` |

All nine refs were read back from the approved GitHub remote. Core subsequently inspected the registered worktrees and local branch tips; it reported no unresolved stash, uncommitted change, or remote-reachability debt. No force-push or branch deletion was used.

The missing local mirror formerly configured as `origin` was not present on disk. The existing `origin` alias was repaired to the repository's already-configured approved GitHub URL; the remote was fetched and the closeout refs verified. The additional `github` and `github-https` remotes were left intact.

## Local-only preservation

The following external or generated material was moved out of the canonical source tree by same-filesystem directory rename. It was not deleted or published:

- 71 cold-benchmark repository clones;
- optional SQLite document-snippet sidecars (the canonical SQLite database remains in place);
- the complete upstream ANN-Benchmarks checkout, including its local tracked modifications, launch markers and Python virtual environment;
- the 10 GB ignored Rust `target/` build/proof tree;
- the ignored FastEmbed cache and generated Graphify output.

The full local archive manifest and its checksum are retained on artPC. Manifest SHA-256: `714df3e95a9fd888959f7fcd7913dc877b6ff6006393217f94ed0a7b35c41408`. The manifest records original paths, inodes, byte counts, file counts, Git HEAD/remote and dirty-state fingerprints where applicable. These materials remain local-only; their contents were not added to the public repository. ANN-Benchmarks is an optional external comparator, not an Amai dependency; it can be re-cloned from its upstream remote when that comparison lane is explicitly needed. Its local modifications and environment remain preserved in the archive.

PostgreSQL, MinIO, NATS, Qdrant and other service data were not moved. PostgreSQL remained healthy during the inventory. To allow the Core scanner to enumerate the protected PostgreSQL data directory, a temporary ACL granted the project account read/traverse permission on directories only; database files remained unreadable. The exact pre-change ACL is backed up in the local archive manifest and is to be restored after the exit check.

## Verification limits

- This closeout pass did not run a new Rust build or test suite. No new test-pass claim is made.
- PostgreSQL health and MinIO readiness were checked after local preservation; PostgreSQL reported accepting connections and MinIO reported ready.
- The Core scanner inspected all registered worktrees and all relevant repository groups. Its final pre-record report contained only `closeout_record_missing`.
- The H0 checkpoint remains revision 318. A final checkpoint write was attempted with the exact existing TaskCtl external reference and expected revision, but Core rejected it because the TaskCtl provider session was stale. Read-only status still reports the external task as `in_progress`, with `externalTaskCtlStatus=session_stale` and cross-system consistency `mismatch`. No TaskCtl lifecycle mutation or fabricated completion was performed.

## Remaining work and authoritative continuation

The machine-readable `PROJECT-CLOSEOUT.json` preserves every open task, goal and role checkpoint returned by Core, with its exact status. In particular:

- Stage B remains unaccepted; Gate 3 is not passed, the required isolated VM qualification and implementation/test evidence are not established, and the final engineering and plain-language reports remain outstanding.
- H3's formal successor/custody-global-writer work remains blocked.
- H1's security review and H2's session-bound design assignment remain failed; H2's later cross-lineage work remains blocked.
- H1, H2 and H3 checkpoints remain blocked. They are not reassigned or marked complete by this account exit.
- H0's checkpoint remains active at revision 318 until the stale TaskCtl provider evidence is reconciled and a fresh checkpoint can be saved against the exact existing external task reference.

The next authorized project work is to resolve the recorded H1/H2/H3 blockers, re-establish exact-hash Stage B review and isolated-host qualification, then implement and verify Stage B. The exit procedure does not require completing these future product goals; it requires recording them truthfully so the permanent roles and a returning owner can continue.
