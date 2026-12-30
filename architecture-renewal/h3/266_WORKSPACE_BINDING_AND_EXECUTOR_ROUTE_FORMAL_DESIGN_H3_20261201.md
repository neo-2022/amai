# H3 — формальная модель неизменяемой привязки Workspace и маршрута исполнителя

**Task:** `AMAI-20261201-95b4ba88`  
**Role:** H3 — Graph Core correctness / formal invariants / test-oracle architecture  
**Disposition:** `DESIGN ONLY · NOT IMPLEMENTED · NOT TESTED · NOT VERIFIED AT RUNTIME`  
**Date:** 2026-12-01  
**Sole output:** `architecture-renewal/h3/266_WORKSPACE_BINDING_AND_EXECUTOR_ROUTE_FORMAL_DESIGN_H3_20261201.md`

---

## 0. Executive finding

This document formalizes a contract for preserving the identity of a workspace from resolution through every subsequent file operation and process operation. It is a design response to the H1 observations supplied in the task card, not a diagnosis of the live DevSpace/JVPS incident.

The important separation is:

1. **Authorization** answers *who may request which operation*.
2. **Workspace binding** answers *which already-resolved filesystem object and workspace generation the request refers to*.
3. **File lease** answers *who may mutate a particular leased path/range, and for which interval/generation*.
4. **Process sandbox** answers *which filesystem, process, network and resource capabilities a spawned process can actually exercise*.

These controls are independent. None is a substitute for another. In particular, a valid role assignment does not pin a filesystem root; a workspace identifier does not prove process confinement; a file lease does not prove executor routing; and a process working directory is not a filesystem sandbox.

**Most consequential public-source fact:** current DevSpace security documentation states that its file tools enforce allowed-root containment, while shell commands do not; shell commands run with the connected user's authority. It also explicitly says worktrees are a workflow boundary, not a security boundary. [1] This establishes that an allowed-root check for file tools cannot be treated as proof that an `exec_command` child is confined to the same root. It does **not** explain why H1 observed a command routed to another workspace before shell start.

H1's task-card facts report: an `open_workspace` call returned the expected workbench workspace ID; a preliminary `pwd` through that ID showed the expected root; a later command through the same DevSpace/JVPS route was redirected/rebound to the Amai repository before shell start; a TaskCtl heartbeat through that route failed with exit code 1 and empty stdout/stderr. H0 reports that ordinary TaskCtl owner/session denials have explicit stderr and exit codes 3–5. H0 explicitly leaves the root cause as `INFRASTRUCTURE / EXECUTION-ROUTE UNKNOWN`. These are **task-card observations**, not independent H3 runtime evidence.

The design recommendation is an immutable **Workspace Binding Capsule** (WBC): an opaque, server-side binding record created only after workspace resolution, holding a pinned root-directory handle and typed identity/generation fields. Each file request and each process request must carry the same immutable binding reference; the executor must verify the binding and its generation at dispatch time. A process session returned by `exec_command` must retain the binding and executor generation for every later `write_stdin` operation. Reopen/rebind creates a *new* binding identity and never silently repoints the old one.

No specific DevSpace implementation defect, root cause, kernel feature availability or deployed sandbox is asserted here.

## 1. Evidence boundary and task constraints

### 1.1 Allowed evidence

This review uses only:
- the H1 incident facts and H0 clarification embedded in task `AMAI-20261201-95b4ba88`;
- public official DevSpace documentation;
- public official Linux kernel documentation and Linux man-pages.

It does not inspect Amai, Chat2Agent, workbench or peer source code, databases, logs, configuration, services, processes or runtime. No file other than this sole output was read or written as a task artifact.

### 1.2 Evidence labels

- **SOURCE FACT** — explicitly stated by a cited official source or in the task-card facts.
- **H3 INFERENCE** — a conclusion drawn from the source facts; not a report of deployed behavior.
- **PROPOSAL** — a candidate contract or control to be evaluated by H0.
- **OWNER-UNKNOWN** — requires owner/architectural decision or implementation evidence not present here.

### 1.3 H1 incident facts, bounded

| Item | Evidence class | What is known | What is not established |
|---|---|---|---|
| Workspace resolution | Task-card observation | H1 opened exact `/home/art/amai-workbench` through official `open_workspace`; it returned a workspace ID. | No independent confirmation by H3 of the resolver's internal record. |
| Initial executor observation | Task-card observation | A preliminary command through that workspace ID reported the expected workbench root. | It does not prove all subsequent calls used the same executor route or process namespace. |
| Later command | Task-card observation | A later command submitted through the same DevSpace/JVPS route was redirected/rebound to `/home/art/agent-memory-index` before shell start. | The component that made the route decision is unknown. |
| TaskCtl heartbeat | Task-card observation | Exit code 1; stdout and stderr empty. | No evidence that this was a normal TaskCtl owner/session denial. |
| H0 clarification | Task-card fact | Typical TaskCtl owner/session denials have explicit stderr and exit codes 3–5. | This does not identify which upstream component failed. |
| Root cause | H0 disposition | `INFRASTRUCTURE / EXECUTION-ROUTE UNKNOWN`. | No implementation or runtime verdict is authorized by this task. |

**Required interpretation:** the observed facts justify a fail-closed design and better end-to-end correlation. They do not prove a specific resolver bug, stale cache, workspace-ID collision, executor-selection defect, shell initialization bug, TaskCtl defect, or malicious redirection.

## 2. Typed identity and binding model

The model must resist accidental substitution among identifiers that look similar but have different authority.

### 2.1 Typed tuple

Define the immutable binding identity:

```text
WorkspaceBindingIdentity WBI = (
  projectId,
  permanentRoleAssistantId,
  canonicalSubjectHash,
  roleAssignmentEpoch,
  taskId,
  taskIncarnation,
  chatExecutorSessionId,
  chatExecutorGeneration,
  workspaceBindingId,
  workspaceGeneration,
  canonicalRootDescriptor,
  rootObjectIdentity,
  executorInstanceId,
  executorRouteGeneration
)
```

The tuple is a *logical identity*. Kernel handles and opaque tokens should not be serialized as ordinary user-controlled strings.

| Field | Type / meaning | Authority class | Invariant |
|---|---|---|---|
| `projectId` | Stable project namespace | Authorization namespace | Must equal the project bound to this request. |
| `permanentRoleAssistantId` | H0/Hn role identity, not an account-derived assistant | Authority address | Must match the active permanent role. |
| `canonicalSubjectHash` | Authenticated account principal | Authority principal | Must be verified by the host; never accept an untrusted presented fingerprint. |
| `roleAssignmentEpoch` | Monotonic assignment incarnation | Authority generation | Reassignment fences older sessions. |
| `taskId` | Exact TaskCtl task | Task scope | Must equal the current request/task authorization. |
| `taskIncarnation` | Monotonic task lifecycle generation | Task generation | Prevents same-ID reuse/ABA from reviving old work. |
| `chatExecutorSessionId` | Actual current ChatGPT/host session identity | Session scope | Audit/connection identity only; not account principal. |
| `chatExecutorGeneration` | Host/executor connection generation | Execution generation | Any restart/rebind that invalidates execution state increments it. |
| `workspaceBindingId` | Opaque server-minted binding ID | Binding capability reference | Never derived from path, project name, CWD or user input. |
| `workspaceGeneration` | Binding lifecycle generation | Binding generation | Never changes in place; rebind creates a new ID/generation. |
| `canonicalRootDescriptor` | Normalized display path plus policy identity | Diagnostic metadata | Not sufficient authority by itself. |
| `rootObjectIdentity` | Pinned directory object, plus supported identity metadata | Object anchor | Prefer an open directory FD; dev/inode/mount identifiers are supporting evidence, not a substitute for a live handle. |
| `executorInstanceId` | Specific server/worker/namespace/process-launcher instance | Execution route | Must be the instance that accepted the binding handoff. |
| `executorRouteGeneration` | Monotonic generation for route selection | Execution generation | A command may not silently move to another executor generation. |

**Explicit non-substitutions:**
- `projectId` is not `workspaceBindingId`.
- `workspaceBindingId` is not an absolute path.
- `workspaceId` returned to a model is an opaque API reference, not a proof of process sandboxing.
- `chatExecutorSessionId` is not `canonicalSubjectHash`.
- `permanentRoleAssistantId` is not a personal mailbox ID.
- `leaseId` is not a root identity or a routing token.
- A PID or PTY session ID is not a durable executor identity without a generation/boot identity.

### 2.2 Binding record and root-object anchor

**PROPOSAL:** after authorization and successful workspace resolution, the resolver creates an immutable server-side record:

```text
WorkspaceBindingRecord = {
  workspaceBindingId,
  workspaceGeneration,
  WBI,
  rootFdHandle,                  // server-owned opaque reference to an open directory FD
  rootStat: { dev, ino, mode },  // diagnostic/object metadata where available
  rootMountId,                   // statx mount ID if supported
  mountPolicyId,
  allowedOperationClasses,
  createdAt,
  expiresAt,
  state: BOUND
}
```

The record's authoritative anchor is a server-owned opened directory handle, not repeated resolution of the original path string. On Linux, an `O_PATH | O_DIRECTORY | O_CLOEXEC` descriptor can represent a filesystem location and be supplied as `dirfd` to `*at()` interfaces; it can also be inspected with `fstat` and used with `fchdir` when it names a directory. [2] The descriptor is therefore a stronger root anchor than a path string, but it does not itself impose all process restrictions.

`statx()` can report inode/device metadata and, where supported, mount IDs. `STATX_MNT_ID` is available since Linux 5.8; `STATX_MNT_ID_UNIQUE` is available since Linux 6.8 and is documented as not being reused while the system is running. [3] These fields are useful for diagnostics and detecting an unexpected mount/root identity change. They do not replace the pinned descriptor: metadata collected by a separate path lookup can race, and values should be treated as supporting identity evidence, not the authority anchor.

**OWNER-UNKNOWN:** whether a deployed resolver can retain/pass directory FDs across its actual executor boundary is not established by the public DevSpace docs reviewed here. The exact IPC/FD-lifetime architecture is not visible in this evidence set.

### 2.3 Binding capsule: one immutable handoff

The proposed WBC is an opaque handle backed by the record above. It is minted by the workspace resolver and consumed by the operation dispatcher/executor. A request envelope contains:

```text
WorkspaceOperationRequest = {
  requestId,
  idempotencyKey,             // where the operation has retry semantics
  operationKind,              // read | write | grep | exec | stdin | ...
  workspaceBindingId,
  workspaceGeneration,
  executorInstanceId,
  executorRouteGeneration,
  callerAuthorityRef,
  taskId,
  taskIncarnation,
  relativePathOrCommandRef,
  fileLeaseRef?,              // only where write authority requires it
  processSessionRef?           // for stdin/poll/cancel of an existing child
}
```

The server derives or verifies `callerAuthorityRef`; it must not trust a caller-supplied role/account string. The request is accepted only if the binding reference, task incarnation, executor instance and generations all match the same immutable record at the *dispatch linearization point*.

**PROPOSAL:** do not return a user-visible raw FD or rely on a model copying a signature correctly. Keep the WBC opaque. The executor should receive a server-authenticated reference to the pinned binding object, or an OS handle transferred through an authenticated local IPC mechanism where appropriate. Linux directory FDs can be transferred with UNIX-domain descriptor passing; the `open(2)` documentation lists descriptor passing via `SCM_RIGHTS` as a supported use of `O_PATH` descriptors. [2] That is an implementation option, not proof that DevSpace currently uses it.

## 3. Four orthogonal controls

The implementation and its diagnostics should report these as separate predicates.

| Control | Predicate | What it proves | What it does not prove |
|---|---|---|---|
| Authorization | `AUTH_OK(subject, role, epoch, task, operation)` | The authenticated principal/active role may request the operation in this project/task. | Which filesystem root the tool will use; that shell is confined. |
| Workspace binding | `BIND_OK(bindingId, bindingGen, rootHandle, executorRouteGen)` | The request is tied to one immutable workspace object and executor route. | File mutation exclusivity; OS-level confinement of arbitrary child code. |
| File lease | `LEASE_OK(leaseId, owner, pathRange, resourceIncarnation, operation, generation)` | A particular path/range is reserved for an authorized mutation by a particular owner/generation. | Workspace root identity; permission to execute a shell; process confinement. |
| Process sandbox | `SANDBOX_OK(processSession, fsPolicy, namespacePolicy, resourcePolicy)` | The child process has the declared OS-enforced capability boundary. | The user's Amai role or TaskCtl task authorization; correctness of the workspace binding record. |

For a file read, require `AUTH_OK ∧ BIND_OK`. For a write, require `AUTH_OK ∧ BIND_OK ∧ LEASE_OK`. For an untrusted or arbitrary shell child, require `AUTH_OK ∧ BIND_OK ∧ SANDBOX_OK`; if the product intentionally runs a trusted user's full-authority shell instead, it must explicitly say so and must not describe it as confined to allowed roots.

### 3.1 Public DevSpace contract and its security consequence

**SOURCE FACT:** DevSpace's public security model says file tools enforce allowed-root containment, but shell commands do not; shell commands run with the connected operating-system user's authority. It cautions not to assume shell execution is sandboxed because file tools are. [1]

**H3 INFERENCE:** a correct `workspaceId` lookup is not enough to prove that `exec_command` is confined to that workspace. A `cwd` set to the workspace root is a convenience/routing property, not a security boundary. For a command route, DevSpace needs either:
- an explicit product-level disclosure that the shell is trusted/full-authority and only its starting directory is selected; or
- a real process sandbox with independently attested filesystem/process/resource restrictions.

The H1 observation of a command running under an unexpected root remains a separate routing-integrity problem even under the full-authority shell model.

### 3.2 CWD is not containment

A directory FD plus `fchdir()` can set the child's current working directory. But the process may still address absolute paths, change directory, access inherited FDs, use other mounted paths or invoke child processes according to its OS credentials. Thus:
- `pwd == expectedRoot` is diagnostic evidence about CWD at one moment.
- It is not proof that later commands, absolute paths or child processes stay within that root.
- Rechecking `pwd` before a command still does not remove a later route/CWD race.
- Every file API should anchor its own path resolution to the binding root; every untrusted process API needs a separate sandbox contract.

## 4. File-path resolution alternatives

### 4.1 Preferred Linux primitive: openat2 relative to a pinned dirfd

Linux `openat2()` extends `openat()` with per-open path-resolution restrictions. Relative paths are resolved relative to `dirfd`; `RESOLVE_IN_ROOT` can also interpret absolute paths relative to that dirfd. [4]

Candidate policies:

| Policy | Kernel behavior | Appropriate use | Trade-off |
|---|---|---|---|
| `RESOLVE_BENEATH` | Rejects resolution that escapes above the starting dirfd; absolute paths and absolute symlink targets are rejected. | Best default for APIs that accept only workspace-relative paths. | Does not define an arbitrary compatibility policy for every symlink/mount; all components still need correct open flags. |
| `RESOLVE_IN_ROOT` | Treats dirfd as a temporary per-operation root; absolute paths and absolute symlinks are interpreted relative to it; `..` at root stays at root. | API whose contract deliberately accepts root-relative/absolute-looking paths inside the workspace. | Different semantics from a strict relative-only API; must be explicit. |
| `RESOLVE_NO_MAGICLINKS` | Rejects magic-link traversal (e.g. procfs magic links). | Should be explicit for untrusted path inputs. | Does not by itself forbid ordinary symlinks. |
| `RESOLVE_NO_SYMLINKS` | Rejects all symlink traversal. | Narrow fallback or especially restrictive paths. | Often breaks legitimate source trees/workspaces; avoid a global ban without product compatibility evidence. |
| `RESOLVE_NO_XDEV` | Rejects traversal across any mount point, including bind mounts. | Only when policy intentionally forbids all mount crossings. | Can reject legitimate bind mounts; Linux man-pages explicitly recommend making this configurable and warn against indiscriminate use. |

The current Linux man-pages document `openat2` as available since Linux 5.6. [4] A robust call should explicitly zero-initialize `struct open_how`, set only intended flags, include `RESOLVE_NO_MAGICLINKS`, and choose `BENEATH` or `IN_ROOT` based on the API's published path semantics. The man page explains that `RESOLVE_BENEATH` / `RESOLVE_IN_ROOT` can return `EAGAIN` if the kernel cannot prove that a concurrent `..` resolution did not escape; `EXDEV` signals an escape or a forbidden mount crossing. [4]

**Fail-closed fallback:** if `openat2` is unavailable or rejects a required semantic flag (e.g. `ENOSYS`, `E2BIG` or unsupported ABI), do not silently retry with ordinary string-based `open()` or a weaker resolution mode. Either:
1. reject that operation with a typed `PathResolutionCapabilityUnavailable`; or
2. use a separately reviewed descriptor-walk fallback, opening each component relative to a pinned dirfd with strict no-follow semantics and a documented compatibility ceiling.

A component-walk fallback can safely be more restrictive, but if it forbids symlinks it may be unsuitable for a general code workspace. Do not silently relax the contract.

### 4.2 Symlinks

Do not make "no symlinks anywhere" the default without compatibility evidence. A practical policy is:
- accept a workspace-relative path;
- allow only symlink resolution semantics that are guaranteed to remain beneath the pinned root;
- forbid magic-link traversal explicitly;
- reject absolute symlink targets under the strict `BENEATH` profile;
- use `IN_ROOT` only if root-relative semantics are intentionally supported;
- return the exact path-resolution errno and the violated policy class.

This is preferable to a separate `realpath()` check followed by `open()`, because the latter can race between validation and use.

### 4.3 Mount and bind-mount behavior

The task must not impose an arbitrary "no mount crossing" rule. Dev workspaces commonly include bind mounts, submounts, container overlays, or generated trees. Linux documents that `RESOLVE_NO_XDEV` blocks both ordinary mounts and bind mounts, and explicitly warns that indiscriminate use can produce spurious failures on systems where bind mounts are used. [5]

**PROPOSAL:** make mount traversal an explicit per-workspace policy:
- `ALLOW_DECLARED_MOUNTS`: cross only the mount roots enumerated in the binding's immutable mount-policy snapshot; retain the binding root as the path anchor and record each crossing in the open result.
- `DENY_ALL_MOUNT_CROSSINGS`: use `RESOLVE_NO_XDEV` for a narrowly defined workspace type whose contract forbids all submounts.
- `UNKNOWN_MOUNT_POLICY`: deny the operation rather than defaulting to allow or deny unpredictably.

**OWNER-UNKNOWN:** whether current DevSpace workspaces rely on nested/bind mounts and which mounts are part of the intended source tree is not established by this task's permitted evidence.

### 4.4 Root rename, replacement and object identity

A canonical path string names a lookup target, not a permanently pinned object. If a directory is renamed or the path is replaced after binding:
- a pinned root FD continues to reference the opened directory object;
- a fresh lookup of the old path can identify a different object;
- the server must not silently switch a live binding from the pinned object to the replacement path.

**PROPOSAL:** define one of two explicit policies on root rename/replacement:
- **PINNED-OBJECT:** continue using the already-open root FD for the lifetime of the binding, but do not claim that its display path still names that object; or
- **PATH-IDENTITY-REQUIRED:** revalidate the path-to-root identity before each new operation; if the path no longer resolves to the same object/mount-policy snapshot, revoke the binding and require a new open.

Do not mix the policies. For a coding workspace whose expected meaning is "the exact directory that was opened", PINNED-OBJECT is generally the more stable object contract; for a product contract that means "whatever now lives at this path", it must explicitly rebind and mint a new identity.

## 5. Process execution: alternatives and limits

### 5.1 Option A — anchored CWD only

Set child CWD using a directory FD (e.g. `fchdir(rootFd)`) and pass a relative starting directory.

- **Strength:** avoids a second pathname lookup to select the initial CWD.
- **Limit:** does not stop absolute-path access, `chdir()`, inherited-FD access, process spawning or access to other user-authorized paths.
- **Disposition:** adequate only as a workspace-start-directory guarantee, not as a security sandbox.

### 5.2 Option B — per-operation dirfd/openat2 for file APIs

For `read`, `write`, `grep` and other file operations, perform the path lookup relative to the binding's pinned directory FD using the declared resolution policy. Never perform a preliminary string containment check and then open by absolute path.

- **Strength:** each operation independently proves root-relative resolution.
- **Limit:** it does not constrain an arbitrary child shell or unrelated APIs that bypass this path.
- **Disposition:** baseline for file-operation containment, combined with AUTH and (for writes) a separate lease.

### 5.3 Option C — mount namespace

A mount namespace gives a process a distinct view of the mount list; subsequent mount/umount changes are isolated by default, subject to shared-subtree propagation rules. [6]

- **Strength:** can provide a process-specific filesystem view, including bind-mounted workspace root and an intentionally restricted read-only/system runtime.
- **Limit:** namespace creation alone does not choose a safe root, remove unwanted inherited mounts, neutralize shared propagation or close inherited FDs. Propagation type matters: shared, private and slave mounts have different propagation behavior. [6]
- **Disposition:** candidate layer for arbitrary shell execution if the runtime can establish a fully specified namespace and root view. The namespace and mount list need an execution attestation; its mere existence is not enough.

### 5.4 Option D — Landlock

Landlock lets a process restrict ambient rights by enforcing an additional, stackable LSM policy over file hierarchies and (on newer ABI versions) network ports. The official kernel documentation recommends detecting the available ABI and applying only supported rights; Landlock was introduced in Linux 5.13 and must be enabled in the kernel configuration/LSM list. [7]

Important limitations:
- Files/directories opened before the sandboxing are not subject to those Landlock restrictions. [8]
- Enforcement is per-thread by default. From Landlock ABI v8, `LANDLOCK_RESTRICT_SELF_TSYNC` can apply the policy across all threads; below ABI v8, the documented equivalence requires the process to be single-threaded when applying the policy. [9]
- Some filesystem rights were added only in later ABI versions. For example, truncation cannot be denied on ABI < 3, device IOCTL restriction requires ABI >= 5, and thread synchronization requires ABI >= 8. [10]

**PROPOSAL:** prepare the process in a single-threaded launcher, close/limit inherited file descriptors, set `no_new_privs`, construct a least-privilege Landlock ruleset, enforce it before untrusted code or worker threads start, and verify the actual returned ABI/capability set. If required rights or thread synchronization are unavailable, fail closed for the sandbox-required command class.

Landlock is complementary to path-root binding: it constrains what the process may access; it does not select which workspace an API request was meant to target.

### 5.5 Option E — cgroup v2 for process lifecycle/resource control

cgroup v2 organizes processes hierarchically and distributes resources. It is not a filesystem path-resolution mechanism. [11] The documented `cgroup.kill` operation kills the cgroup and all descendant cgroups with SIGKILL and handles concurrent forks/migrations. [12]

**PROPOSAL:** bind each executor process tree to an execution record and cgroup lifecycle so revocation/timeout can stop the child tree and collect terminal state. This is a lifecycle/resource-control layer, not a substitute for mount namespace or Landlock. A cgroup does not determine the root directory for `openat()`.

### 5.6 Layered composition recommended for evaluation

| Layer | Candidate primitive | Primary guarantee | Fallback behavior |
|---|---|---|---|
| Workspace identity | Immutable WBC + pinned root FD | Same workspace object across operations | Reject stale/missing binding |
| File path lookup | `openat2(dirfd, …)` with explicit resolve flags | No path escape during lookup | Safe descriptor-walk or fail closed |
| Process mount view | Dedicated mount namespace with explicit propagation policy | Bounded visible filesystem topology | Reject sandbox-required spawn |
| Process filesystem rights | Landlock with verified ABI/rights | Limits process file/network actions | Reject if required rights absent |
| Process lifetime/resources | cgroup v2 / `cgroup.kill` | Resource and child-tree lifecycle control | Report unavailable lifecycle guarantee |
| Authorization | Host/TaskCtl current role/task check | Correct principal/task may request action | Deny |
| Write exclusivity | Exact file lease + resource incarnation | No conflicting authorized writer | Deny write |

This is a candidate layered model, not an approved technology choice. H0 must decide whether the product requires a hard shell sandbox or explicitly provides trusted full-authority shell access.

## 6. Immutable state machine and handoff protocol

### 6.1 States

```text
UNBOUND
  └─ resolve + authorize + pin root ─> RESOLVING
RESOLVING
  ├─ root and executor binding proven ─> BOUND
  └─ any uncertainty / unsupported requirement ─> INVALID
BOUND
  ├─ authenticated operation dispatch ─> ACTIVE
  ├─ explicit close / expiry / revocation ─> REVOKED
  └─ root/route generation mismatch ─> INVALID
ACTIVE
  ├─ operation completed; binding unchanged ─> BOUND
  ├─ process session created and pinned ─> ACTIVE_PROCESS
  └─ mismatch / lost route / unexpected remap ─> INVALID
ACTIVE_PROCESS
  ├─ same process session + same binding/executor generations ─> ACTIVE_PROCESS
  ├─ process exits / cancelled / cgroup drained ─> BOUND
  └─ session/binding/executor mismatch ─> INVALID
INVALID
  └─ close handles, stop children, emit typed failure ─> REVOKED
REVOKED
  └─ new open_workspace/resolution ─> new independent UNBOUND→RESOLVING cycle
```

A re-open must create a **new `workspaceBindingId`**. A binding record is never edited to point from root A to root B. A new task incarnation, assignment epoch, executor instance or root object identity likewise invalidates prior binding references unless an explicit owner-approved compatibility rule states otherwise.

### 6.2 Atomic resolver-to-executor handoff

**PROPOSAL:** make the handoff one server-side operation, not a sequence of loosely coupled client-visible steps:

1. Authenticate subject and resolve current project role/assignment epoch.
2. Verify task identity/incarnation and operation authorization.
3. Resolve the requested workspace under configured allowed-root policy.
4. Open and pin the root object; capture supporting root/mount metadata and a mount-policy identifier.
5. Allocate immutable `workspaceBindingId` and `workspaceGeneration`.
6. Select a concrete executor instance/route and record `executorInstanceId` and `executorRouteGeneration`.
7. Transfer/reference the pinned binding handle to the executor through a trusted server-side channel.
8. Executor validates and stores the binding generation; returns an acceptance acknowledgement with the same binding ID/generation and executor instance.
9. Only then return the workspace handle as `BOUND` to the host/model.

If any step fails or the returned executor acknowledgement differs, close all provisional handles and return a typed failure. Never "repair" the mismatch by silently choosing another workspace or executor.

### 6.3 Per-operation dispatch

For each file operation:
- validate AUTH;
- load the immutable WBC by opaque binding ID;
- compare the binding generation, caller/task/role generation and executor route generation;
- resolve the target path from the pinned root FD;
- for a write, verify the exact file lease/resource incarnation;
- perform the operation using the already-opened target FD;
- emit a terminal result referencing the same binding/request IDs.

For `exec_command`:
- repeat the same AUTH and BIND checks;
- establish the process sandbox before untrusted command execution, if the product promises confinement;
- record `processSessionRef -> (workspaceBindingId, bindingGeneration, executorInstanceId, executorRouteGeneration, processTree/cgroup)`;
- return only after the actual child spawn was accepted by that executor.

For `write_stdin`, process polling and cancellation:
- do **not** resolve a fresh workspace using the currently selected workspace ID;
- load the existing process-session record and require exact equality of its bound WBC/executor generations;
- reject a stale session after any executor restart/rebind;
- do not attach the process to a newly opened workspace merely because its CWD string matches.

### 6.4 Invariants

| ID | Formal requirement | Failure prevented |
|---|---|---|
| WBI-01 | Every operation has exactly one authenticated principal and task scope. | Cross-account / cross-task authority confusion. |
| WBI-02 | `workspaceBindingId` maps to one immutable WBI/root object for its lifetime. | Workspace ID repointing and ABA. |
| WBI-03 | No file operation resolves a path against a global CWD or untrusted absolute path; all paths are resolved from the pinned root FD. | Path traversal and mutable-CWD race. |
| WBI-04 | Every dispatch verifies workspace and executor generations atomically at the handoff/accept boundary. | Wrong-executor selection or stale route. |
| WBI-05 | A process session retains the original binding and executor generation until terminal process state. | `write_stdin` / poll / cancel attaching to a different workspace. |
| WBI-06 | `fchdir`/CWD evidence is not reported as process sandbox evidence. | False security claims. |
| WBI-07 | File leases are separately checked for writes and never select the workspace root. | Lease/root substitution. |
| WBI-08 | Missing binding, unsupported resolution controls, generation mismatch or ambiguous dispatch fails closed. | Unsafe fallback on uncertainty. |
| WBI-09 | Rebinding always allocates a new binding identity and fences old handles. | Stale ID silently following a new path. |
| WBI-10 | A restored executor increments its execution generation before accepting prior session references. | Executor restart/restore ABA. |
| WBI-11 | Child-process lifecycle is tied to the originating process session and can be terminally drained/cancelled. | Orphaned child processes after revocation. |
| WBI-12 | Error telemetry identifies the failed layer without carrying secrets or command content. | Misclassification and unsafe diagnosis. |
| WBI-13 | No shell operation is described as root-confined unless a process sandbox attestation exists. | Confusing CWD with confinement. |
| WBI-14 | Root metadata is checked against the pinned handle where possible; metadata is supporting evidence, not the handle itself. | Path/object identity race. |

### 6.5 Compact acceptance predicate

Let:
- `A` = current authorization valid;
- `B` = immutable binding and root-object handle valid;
- `E` = executor instance/generation equals binding's pinned route;
- `P` = path resolution stays within declared root/mount policy;
- `L` = exact file lease valid (only for write-like operations);
- `S` = required process sandbox attestation valid (only for sandbox-required child execution).

Then:
- file read: `ACCEPT = A ∧ B ∧ E ∧ P`;
- file write: `ACCEPT = A ∧ B ∧ E ∧ P ∧ L`;
- sandbox-required command: `ACCEPT = A ∧ B ∧ E ∧ S`;
- trusted full-authority command: `ACCEPT = A ∧ B ∧ E`, but its documentation must explicitly say that allowed-root containment does not limit shell authority.

A predicate omitted from a path must not be inferred to have passed. For example, a successful file `read` is not evidence that `S` passed.

## 7. Failure classification and diagnostic telemetry

### 7.1 Typed error taxonomy

| Layer | Example error | Meaning | Safe next action |
|---|---|---|---|
| Authentication | `UnauthenticatedSubject` | Host principal absent/invalid. | Re-authenticate through supported host flow; do not retry as another identity. |
| Role/assignment | `RoleEpochMismatch` | Current role assignment differs from the request. | Reject; bootstrap/attach under current assignment. |
| Task authorization | `TaskOwnerOrIncarnationMismatch` | Request belongs to an old/wrong task incarnation. | Reject; do not modify ownership or reuse task ID. |
| Workspace resolution | `WorkspaceNotFound` / `AllowedRootDenied` | Resolver could not map requested workspace under policy. | Return exact layer/status; no alternate root search. |
| Binding lookup | `WorkspaceBindingUnknown` / `BindingRevoked` | Opaque handle absent, expired or revoked. | Require explicit new open; do not reconstruct from path. |
| Root/path resolution | `PathEscape` / `MagicLinkDenied` / `MountPolicyDenied` | openat2 or fallback rejected the path. | Return path-policy error; don't relax flags automatically. |
| Executor selection | `ExecutorRouteUnavailable` | No eligible executor for the exact binding. | Retry only with same immutable binding and idempotency semantics; otherwise fail. |
| Executor binding | `ExecutorBindingMismatch` | Executor acknowledges another root, binding or generation. | Abort before process spawn; close provisional state; raise infrastructure incident. |
| Child spawn | `SpawnRejected` | Pinned executor accepted request but OS spawn failed. | Return real errno/exit status. |
| Shell init | `ShellInitializationFailed` | Child started but command shell/bootstrap failed. | Preserve spawn/exit facts; do not mislabel as TaskCtl denial. |
| Process session | `ProcessSessionBindingMismatch` | stdin/poll/cancel refers to a different binding/executor generation. | Reject without redirect. |
| Lease | `FileLeaseDenied` | Workspace is correct but mutation reservation is not. | Deny write; no alternate output file. |
| TaskCtl | `TaskCtlOwnerDenied` / `TaskCtlSessionDenied` | TaskCtl itself returned a typed authorization failure. | Preserve its exact exit code/stderr; don't conflate with route errors. |

A nonzero exit code with empty stdout/stderr must remain `EXECUTION_FAILURE_UNCLASSIFIED` until the failing layer is known. It is not evidence by itself of TaskCtl authorization failure or of an upstream workspace redirect.

### 7.2 Minimal diagnostic event

**PROPOSAL:** emit structured, correlated events for resolution, dispatch, executor acceptance, spawn and terminal process result:

```text
{
  requestId,
  correlationId,
  operationKind,
  workspaceIdHash,             // opaque/pseudonymous; no bearer token
  workspaceBindingIdHash,
  workspaceGeneration,
  projectId,
  roleId,
  roleAssignmentEpoch,
  taskId,
  taskIncarnation,
  subjectFingerprintHash,      // never raw subject
  chatExecutorSessionHash,
  chatExecutorGeneration,
  executorInstanceId,
  executorRouteGeneration,
  rootObject: { dev, ino, mountId, mountIdUnique? },
  mountPolicyId,
  pathPolicyId,
  fileLeaseIdHash?,
  processSessionIdHash?,
  requestedWorkspaceIdHash,
  resolvedBindingIdHash,
  executorAcceptedBindingIdHash,
  requestedCwdClass,           // relative/workspace/absolute/unknown; not necessarily raw command text
  effectiveCwdFingerprint,
  stage,                       // auth|resolve|bind|route|dispatch|spawn|shell-init|taskctl|terminal
  statusCode,
  errnoOrExitCode?,
  timestamps
}
```

Do not log bearer tokens, raw subject/session values, private keys, environment contents, command text, arbitrary stdout/stderr, or full secret-bearing arguments. If command diagnostics are essential, store a redacted or keyed digest separately under a controlled retention policy. The public DevSpace documentation notes that shell command previews are off unless explicitly enabled because commands may contain secrets; its native file-download logs deliberately exclude raw credentials/content. [1]

### 7.3 Diagnostic decision matrix for the H1 symptom

| Observation | Evidence needed to localize | Correct classification if missing |
|---|---|---|
| `open_workspace` returns correct ID | Resolver record binds ID to canonical root/object identity. | `WORKSPACE_RESOLUTION_OBSERVED`, internal binding unknown. |
| First command reports expected `pwd` | Dispatch record and executor acceptance for that request ID. | `ONE_EXECUTION_CWD_OBSERVED`, route continuity unknown. |
| Later command runs under different root | Resolver ID, dispatch binding ID, executor instance/gen, child CWD, and spawn receipt correlated by request ID. | `EXECUTION_ROUTE_MISMATCH_UNKNOWN_LAYER`. |
| Command fails before shell start | Host/router/dispatcher/spawn layer result with typed status. | `PRE_SPAWN_FAILURE_UNCLASSIFIED`. |
| TaskCtl outputs nonstandard failure | Exact TaskCtl process exit code and stderr, plus proof that intended executable ran under intended binding. | `TASKCTL_NOT_YET_PROVEN`. |

The smallest decisive evidence chain is: `workspace-open request → resolver binding receipt → command dispatch request → executor binding acknowledgement → spawn receipt → process-session binding → terminal result`. A `pwd` line alone cannot bridge those records.

## 8. Adversarial schedules — design only

All schedules below are **DESIGN ONLY / NOT RUN**. They are distinct logical interleavings to be modelled or tested only under a future explicit task and approved isolated environment. No live probes, runtime experiments or model-checking were performed here.

| ID | Interleaving / adversarial condition | Required result |
|---|---|---|
| S01 — wrong-root router | Resolver binds W-A; executor router accidentally supplies W-B before process spawn. | Executor acknowledgement binding ID/generation differs; abort before spawn, typed `ExecutorBindingMismatch`. |
| S02 — stale workspace handle | Caller reuses a workspace ID after explicit close/rebind. | Old ID remains revoked/expired; no lookup by current path or project default. |
| S03 — same path, different workspace identity | Two workspace opens resolve the same display path but distinct workspace lifecycle records. | Do not merge based on path equality; require matching binding ID/generation and root handle. |
| S04 — root rename/replacement | Bound path is renamed; attacker creates a new directory/symlink at the old string. | PINNED-OBJECT stays on original FD or PATH-IDENTITY-REQUIRED revokes; never silently follows replacement. |
| S05 — nested symlink swap | A directory component is replaced with a symlink during lookup to point outside root. | `openat2` resolution policy rejects escape; no check-then-open by path string. |
| S06 — parent traversal | Request includes `../`, `../../` or equivalent encoded traversal. | Reject according to BENEATH/IN_ROOT API semantics; no normalization-only trust. |
| S07 — absolute path / magic link | Request tries `/etc/passwd` or `/proc/<pid>/fd/<n>`. | Absolute path rejected by BENEATH or interpreted under IN_ROOT; magic link rejected explicitly. |
| S08 — declared bind mount | Workspace legitimately contains a bind-mounted directory. | Mount policy decides explicitly; do not treat all mounts as escapes by default. |
| S09 — undeclared mount replacement | An allowed directory gains a mount with a different mount identity/policy. | Reject or revoke according to mount policy; record mount identity mismatch. |
| S10 — namespace propagation race | A parent/shared mount change propagates during or after namespace creation. | Executor namespace policy records propagation; child remains on declared view or spawn fails closed. |
| S11 — executor restart / generation ABA | Executor process restarts while the model still holds old workspace/process references. | New executor generation fences old handles and process-session references; no automatic recovery by path string. |
| S12 — concurrent dispatch crossover | Two simultaneous calls target W-A and W-B; router/cache slot is overwritten or reused. | Each request's immutable binding is validated atomically; there is no mutable global "current workspace" slot. |
| S13 — `write_stdin` after opening another workspace | Process P starts under W-A; host opens W-B, then polls/sends input to P. | Process-session record remains pinned to W-A and original executor generation; W-B cannot retarget P. |
| S14 — file lease for wrong root | Lease L-A is valid for a path called `src/file.rs`, but request binding is W-B. | Reject; lease path label cannot authorize or select root W-A. |
| S15 — Landlock applied after worker threads exist | Launcher applies a Landlock policy without TSYNC on a multithreaded process. | Sandbox attestation fails unless policy was applied before threads or ABI >=8 TSYNC was successfully used. |
| S16 — inherited FD before Landlock | Child inherits a file FD opened outside the intended root before ruleset enforcement. | Sandbox construction closes/limits the FD set or records an explicit, reviewed capability; no full-root-confined claim. |
| S17 — `openat2` unavailable/unsupported | Kernel returns ENOSYS/E2BIG/EINVAL for required resolution controls. | Fail closed for the required security profile or use only a separately reviewed descriptor-walk fallback. |
| S18 — TaskCtl failure mislabelled as route failure | Correct executor reaches TaskCtl, which rejects owner/session; or executor never starts. | Preserve stage-specific evidence and actual exit/stderr; never infer TaskCtl denial from an empty generic exit result. |

## 9. Alternative designs and trade-offs

| Alternative | Strength | Weakness / failure mode | H3 assessment |
|---|---|---|---|
| **A. Mutable current-workspace slot** | Minimal state; simple to implement. | Concurrent opens and retries can overwrite it; process sessions can drift to the last-selected workspace. | Reject for multi-workspace/concurrent host. |
| **B. Carry absolute root path on every operation** | Easy to serialize and debug. | Path can be replaced, symlink/mount resolution can race, and path equality is not object identity. | Insufficient as authority. |
| **C. Workspace ID -> root path lookup** | Better than a free path; matches the documented model where a workspace ID is reused. | Still does not prove the same root object/executor route was handed to every operation; no process sandbox implication. | Useful API lookup, not a complete safety contract. |
| **D. Immutable WBC + pinned root FD + executor acknowledgement** | Stable per-request identity, supports strict auditing, closes mutable-slot and path-lookup gaps. | Requires server-side handle lifetime, generation management and route plumbing. | **Preferred architecture candidate** for exact workspace identity. |
| **E. WBC + openat2 for file tools only** | Strong path containment at each operation. | Does not confine arbitrary shell commands or inherited descriptors. | Baseline file-tool design; pair with explicit shell model. |
| **F. WBC + dedicated mount namespace + Landlock + cgroup lifecycle** | Adds process filesystem policy, view isolation and child/resource lifecycle. | More kernel capability/ABI complexity; mount propagation, pre-opened FDs, TSYNC and runtime policy all need attestation. | Preferred candidate only if arbitrary shell commands must be confined. |
| **G. CWD-only process start** | Low complexity, deterministic starting directory when anchored by FD. | No absolute-path or process-tree confinement. | Acceptable only when clearly disclosed as a trusted full-authority shell. |

### 9.1 Recommended minimal architecture

The minimum change that addresses the binding/routing correctness question is not a full container system:

1. immutable WBC record with a server-owned pinned root directory handle;
2. request-level binding ID/generation carried through router and executor;
3. executor-side equality/acceptance acknowledgement before operation/spawn;
4. process-session records pinning WBC/executor generation for stdin/poll/cancel;
5. root-relative `openat2` file operations with explicit symlink/mount policy;
6. a distinct `SANDBOX_ATTESTATION` requirement only for command modes promised to be confined.

This allows DevSpace to continue to offer a deliberately trusted, full-authority shell if that is the intended product model, while still preventing *accidental workspace remapping*. It does not falsely market allowed-root file tools as a sandbox.

### 9.2 Optional stronger execution profile

For an explicitly sandboxed command class, evaluate a single-purpose child launcher that:
- accepts only a verified WBC reference;
- receives/pins the workspace directory FD;
- creates a dedicated mount namespace with explicit propagation policy;
- exposes only approved mounts and a minimal runtime;
- applies Landlock to the child before arbitrary code and before untrusted threads begin;
- constrains process count/memory/CPU and kills the child subtree on revocation/timeout through a cgroup lifecycle;
- returns a sandbox attestation tied to the process-session ID, WBC generation and executor generation.

This must be treated as a different execution contract from a normal developer shell. It needs compatibility/performance study and owner approval; it is not prescribed by the present design-only task.

## 10. Scope of the public documentation review

### Source facts used

1. **DevSpace Security Model:** file tools enforce allowed-root containment; shell commands do not and run with the user's account authority; worktrees are workflow boundaries, not security boundaries. [1]
2. **DevSpace Workspaces:** a host calls `open_workspace` once; every later read/patch/command/review call reuses its workspace ID; workspace IDs are documented as surviving server restarts. [13]
3. **Linux `openat2(2)`:** `dirfd` anchors relative path resolution; BENEATH/IN_ROOT/NO_MAGICLINKS/NO_XDEV have distinct semantics; syscall introduced in Linux 5.6. [4], [5]
4. **Linux `O_PATH` / `*at()` interfaces:** a directory FD is a location handle usable as `dirfd`; descriptors may be passed with `SCM_RIGHTS`. [2]
5. **Linux `statx(2)`:** mount IDs and their version/uniqueness semantics are supporting metadata. [3]
6. **Landlock:** per-process/thread filesystem and network restrictions, ABI capability detection, pre-opened FD caveat and TSYNC ABI 8. [7]–[10]
7. **Mount namespaces:** separate mount lists with shared-subtree propagation semantics. [6]
8. **cgroup v2:** process/resource organization and cgroup.kill lifecycle semantics. [11], [12]

### Public DevSpace documentation limits

The public DevSpace pages describe the model-facing workspace ID reuse and the distinction between file tools and shell authority. They do **not** expose the internal route resolver, executor selection algorithm, binding-record schema, cross-process FD passing implementation, actual process sandbox, root-mount identity or TaskCtl dispatch path. [1], [13]

Therefore this report does not infer a specific DevSpace/JVPS implementation from public docs. The H1 incident remains a reported route mismatch with an unknown failing component.

## 11. Residual unknowns and decisions for H0

| Question | Status | Decision/evidence needed |
|---|---|---|
| Which component selected the unexpected Amai root for the later H1 command? | OWNER-UNKNOWN | Correlated resolver/dispatcher/executor request records, collected by the authorized owner/infrastructure operator. |
| Did the executor accept a workspace binding different from the one returned by `open_workspace`? | OWNER-UNKNOWN | Executor acknowledgement containing binding ID/generation. |
| Was the command child spawned at all, or did the failure occur before spawn? | OWNER-UNKNOWN | Typed dispatch and spawn receipts with request correlation. |
| Does current DevSpace retain/pin a directory FD per workspace? | OWNER-UNKNOWN | Public docs reviewed here do not specify this internal detail; requires source review under a separate exact task. |
| Are process-session IDs pinned to workspace/executor generation? | OWNER-UNKNOWN | Source/design evidence or a permitted isolated test task. |
| Does the current shell have any process sandbox beyond a chosen CWD? | SOURCE FACT / OWNER-UNKNOWN | Public docs say shell commands are not constrained by allowed roots and run with user authority [1]; other additional sandbox layers are not proven here. |
| Which mount crossings/symlinks must a valid workspace support? | OWNER-UNKNOWN | Product compatibility inventory and approved policy. |
| Is the host kernel capable of openat2 / Landlock ABI / namespaces / cgroup v2? | OWNER-UNKNOWN | Host inspection is outside this task; no runtime query was made. |
| Does Amai need a restricted shell or only correct workspace routing for a trusted shell? | OWNER-UNKNOWN | Product/owner decision; don't conflate these goals. |
| Which telemetry fields may be retained and for how long? | OWNER-UNKNOWN | Privacy/retention policy owner decision. |

### Questions proposed for H0

1. Should the WBC contract be treated as a general DevSpace platform invariant for every workspace-aware tool, or a narrower contract limited to the Amai/H1 observed integration?
2. Is the required command guarantee **correct starting workspace** or **hard filesystem/process confinement**? These are distinct acceptance criteria.
3. Is a root pinned to the opened directory object (PINNED-OBJECT) acceptable when the display path is renamed, or must path replacement revoke the binding?
4. Which mount/symlink compatibility profile is approved for development workspaces?
5. Should a mismatch emit a typed infrastructure error before spawn and stop the process route, even where an alternate executor could have run the command? H3 recommends yes; no silent fallback.

## 12. Acceptance boundary

This report is a formal design candidate only.

- The H1 root cause remains **UNKNOWN**.
- All schedules S01–S18 are **DESIGN ONLY / NOT RUN**.
- No source code, tests, configuration, database, service, runtime, shell executor, host/kernel capability or process tree was inspected or modified for the task.
- No model checker, executable proof, test oracle or benchmark was run.
- No kernel primitive or sandbox deployment is selected or adopted.
- This document does not accept or modify R3 #255/#263, H2 #265, H1 outputs, Stage B, Stage C, Gate 3 or any other project gate.
- No implementation authority is created by this report.

---

## References

All sources below are public official documentation, consulted on 2026-12-01. The task is design-only; links are given so a later exact-scope implementation review can pin versions/hashes.

[1] DevSpace, **Security model**, https://devspace.run/docs/concepts/security/ — allowed-root enforcement for file tools versus shell authority; workflow/security boundary distinction.

[2] Linux man-pages 6.15, **open(2) / openat(2)**, https://man7.org/linux/man-pages/man2/openat.2.html — O_PATH, directory descriptors, *at() relative resolution, descriptor passing.

[3] Linux man-pages 6.19, **statx(2)**, https://man7.org/linux/man-pages/man2/statx.2.html — STATX_MNT_ID and STATX_MNT_ID_UNIQUE.

[4] Linux man-pages 6.19 (2026-07-02), **openat2(2)**, https://man7.org/linux/man-pages/man2/openat2.2.html — dirfd semantics, RESOLVE_BENEATH/IN_ROOT/NO_MAGICLINKS, EAGAIN/EXDEV and Linux 5.6 history.

[5] Linux man-pages 6.19, **openat2(2), RESOLVE_NO_XDEV**, https://man7.org/linux/man-pages/man2/openat2.2.html — mount/bind-mount crossing semantics and warning against indiscriminate use.

[6] Linux man-pages, **mount_namespaces(7)**, https://man7.org/linux/man-pages/man7/mount_namespaces.7.html — namespace mount-list isolation and shared/private/slave propagation.

[7] Linux kernel documentation v7.0 (March 2026), **Landlock: unprivileged access control**, https://www.kernel.org/doc/html/v7.0/userspace-api/landlock.html — purpose, rulesets, ABI discovery and support.

[8] Linux kernel documentation v7.0, **Landlock filesystem limitations**, https://www.kernel.org/doc/html/v7.0/userspace-api/landlock.html — files opened before sandboxing are not subject to those restrictions.

[9] Linux kernel documentation v7.0, **Landlock thread synchronization**, https://www.kernel.org/doc/html/v7.0/userspace-api/landlock.html — LANDLOCK_RESTRICT_SELF_TSYNC and ABI version 8.

[10] Linux kernel documentation v7.0, **Landlock ABI limitations**, https://www.kernel.org/doc/html/v7.0/userspace-api/landlock.html — feature rights introduced in ABI versions 2–8.

[11] Linux kernel documentation 6.12, **Control Group v2**, https://docs.kernel.org/6.12/admin-guide/cgroup-v2.html — process hierarchy and resource distribution.

[12] Linux kernel documentation 6.12, **cgroup.kill**, https://docs.kernel.org/6.12/admin-guide/cgroup-v2.html — killing a cgroup subtree and handling concurrent forks/migrations.

[13] DevSpace, **Workspaces**, https://devspace.run/docs/concepts/workspaces/ — open_workspace/workspace_id lifecycle and reuse for later read/patch/command/review calls.
