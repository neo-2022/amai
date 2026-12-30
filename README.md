<p align="center">
  <img src="brand/amai_lockup.svg" alt="Amai" width="360">
</p>

<p align="center">
  Memory and continuity for AI agents.
</p>

<p align="center">
  <a href="https://github.com/neo-2022/amai"><img alt="Repo" src="https://img.shields.io/badge/repo-GitHub-181717"></a>
  <img alt="License" src="https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-1f6feb">
  <img alt="Verified contour" src="https://img.shields.io/badge/verified-Linux%20%2B%20VS%20Code%2FCodium-2ea043">
</p>

# Amai

`Amai` — внешний memory/continuity слой для AI-агентов.
Он живет как отдельный repo и подключается к клиентам как `MCP stdio server`.
Для project-scoped работы проект привязывается к canonical `repo_root`: если в workspace есть подпапка с похожим названием, Amai не должен заводить второй проект и должен вернуться к уже bound project.

## Проверенный контур

- ОС: `Ubuntu` / `Debian`
- Клиент: `VS Code` / `Codium`, `Hermes`
- Подключение: MCP stdio server; continuity restore доступен через `amai_continuity_startup`, а автоматический вызов конкретным клиентом требует отдельного live-доказательства

## Основной живой сценарий
Запись, мгновенный смысловой и буквальный поиск, точное время, происхождение, графовая связь, замена старого факта, сырой журнал, защита долговечных данных от забывания и восстановление после удаления местного кэша.

## Граф задач и доказательств

Текущий активный extension связывает task nodes с версионированными evidence references на memory items, memory provenance, code documents и code symbols. Ссылки сохраняют исходную ревизию, показывают устаревание и отклоняют создание связи, если источник изменился во время записи. Это ещё теневой контур восстановления: ExecCtl остаётся авторитетным до прохождения отдельного gate. Подробности и ограничения: Implementation Status (docs/IMPLEMENTATION_STATUS.md), Implementation Gates (docs/IMPLEMENTATION_GATES.md).

## Текущий порядок разработки

Графы памяти, задач и доказательств — основная активная инженерная линия Amai. Приоритет — довести графовые слои и все пути их использования до согласованного, проверенного состояния, затем подготовить полный понятный отчёт об архитектуре, потоке данных, происхождении и актуальности записей, изоляции, отказах, восстановлении и фактических доказательствах. Графовые проекции и предварительные представления не становятся источником истины автоматически: до отдельного gate ExecCtl остаётся управляющим источником, а `truth_claim=false`.

Amai-native Tokenomics — вторичное параллельное направление. Оно не должно задерживать графовую разработку, её проверки или обязательный итоговый отчёт. Подробная последовательность закреплена в рабочих директивах владельца `OWNER-DIRECTIVE-20261108-GRAPH-FIRST-001` и `OWNER-DIRECTIVE-20261108-TOKENOMICS-001` в `amai-workbench`.

Текущий дизайн-статус Graph Core, контрольные fingerprints, открытые решения и gates отражаются в [Implementation Status](docs/IMPLEMENTATION_STATUS.md), [Architecture](docs/ARCHITECTURE.md), [Global Memory Roadmap](docs/AMAI_GLOBAL_MEMORY_ROADMAP.md) и [System Overview](docs/AMAI_SYSTEM_OVERVIEW.md). R2 V2 (SHA `d02234ae791fa27b380ea97ed35e325c52f146c982da073b1f29db1518200c4a`) прошёл независимые H1/H2/H3 exact-hash post-аудиты. Создан неизменяемый R3 correction addendum (SHA `bc5bb1afedeb75cf6af0843db68ea2b700398b9a660ed6a9a6f064a9485dac7a`); выбран A2 prefix_blocking без нового курсора. R3 прошёл exact-hash post-аудит всеми тремя ролями. H2 и H3 подтвердили один общий P2 по binding фактического effect caller/delegation в Mode A; H1 выявил отдельный P2 по трассируемости пятидельта-аудита H3. Оригинальные UUID f7e08ad5 восстановить нельзя; H3 выпустил заменяющую re-attestation `8e92f8f1-58a1-43b0-8e18-4c85f4da90bf`, отдельно подтверждённую ACK-сообщением архитектора `c53ed6df-5e32-4f04-927c-5b42e30b9fea`. R4 сохранит факт невосстановимости оригинальных UUID и сошлётся на замену. R3 неизменяем. R4 correction addendum создан (SHA `b28cae8e48290fe1f77c7e7e7dfd277176912414e2bdb6fc60d3d790c49e8c88`) и проходит exact-hash post-аудит: R4 окончательно принят как неизменяемый DESIGN-ONLY successor: H1 0c1f18b2 и H3 a8b1dc9f — P0/P1/P2=0, P3-01 OWNER_UNKNOWN перенесён; H2 7a815900 + supplemental ad590ed6 — P0/P1/P2/P3=0, source-verification P3 закрыт после прямой передачи H3 note 8eeb9bbd. Все три role-audit reconciled. Отдельный H2 actor/claim-holder P2 ef1db418 не смешивается с effect-caller P2 R4. H1 security review 81fc799e установил остаточную неоднозначность в R3 §8: `claim_holder_id and/or capability digest` допускает одностороннюю проверку; сценарий H1/C1 → H2/C1 может не выявить подмену holder, если проверяется только digest. Это недоказанный runtime gap, не наблюдавшийся exploit. Подготовлен R5 pre-review (не заморожен): workbench `GRAPH_CORE_HOLDER_BINDING_R5_PRE_REVIEW_20261112.md`, SHA 7633b9d46ecc4874d7620a2af0fd51f203bbe35df7e2ea32e48c3f935d170b3a. H2 consistency/SRE и H3 formal review поручены на тех же permanent tasks; до их точных заключений R5 не фиксируется. R3/R4 неизменны; effect_caller P2 087905be отдельный и уже исправлен R4. Финальная adjudication сохранена в amai-workbench, SHA-256 cd2c54b7a2e927e3cd3c96fe0fc963b1aeca70394b3a4994a6876f42e3490e42. R4 добавляет effect-caller/delegation atomic binding и traceable H3 five-delta replacement evidence. P3 по BEYOND_USE остаётся OWNER_UNKNOWN. R2/R3/R4 остаются DESIGN ONLY и не означают, что Graph Core реализован или прошёл runtime proof.

Для качества Graph Core используется независимое разделение инженерных проверок: H1 — security/privacy/tenant isolation/red-team; H2 — data consistency/concurrency/performance/resource control/SRE; H3 — формальная корректность Graph Core и архитектура независимых test oracle. Эти роли относятся к процессу разработки и аудита, а не являются runtime-компонентами Amai.

Текущая сквозная целевая архитектура Graph Core, WMA и адаптивных вычислений описана в [Graph Core, Compute and Adaptive Resource Model](docs/GRAPH_CORE_COMPUTE_AND_ADAPTIVE_RESOURCE_MODEL_20261113.md). Она связывает Memory Core, пять доменов графов, научные модели, AGOP, полный CPU-путь, необязательное GPU-ускорение и общий ресурсный предел Amai. По целевому контракту Resource Governor сокращает собственную долю Amai при росте внешней нагрузки, включая бюджеты интерактивной активации при критическом давлении. Воспроизводимый протокол нагрузок AGOP, включая CPU-only/GPU, конкурирующую нагрузку и полный стек, подготовлен в `amai-workbench/architecture-renewal/12_AGOP_REPRODUCIBLE_BENCHMARK_PROTOCOL_2026-11-13.md`; измерения ещё не запускались.

Обязательный companion для всех решений по Graph Core, Memory Core, WMA и производительности — pinned baseline `amai-workbench/architecture-renewal/01_TARGET_REQUIREMENTS.md`. Он задаёт применимость и статус целевых показателей; вместе с ним читать AGOP protocol и вычислительную модель. Числа и статусы не дублировать в README: перед каждым существенным проектным решением сверять канонический baseline и не смешивать разные workload/latency contours.

## Быстрый старт

### 1) Materialize repo

```bash
git clone --depth 1 https://github.com/neo-2022/amai.git "${HOME}/.local/share/amai/repo"
cd "${HOME}/.local/share/amai/repo"
```

Если `git` недоступен, можно materialize тот же repo через `codeload.github.com`:

```bash
tmp="$(mktemp -d)" && \
clone_dir="${HOME}/.local/share/amai/repo" && \
curl -fL --retry 5 --retry-delay 1 --retry-all-errors \
  -o "$tmp/amai.tgz" \
  https://codeload.github.com/neo-2022/amai/tar.gz/refs/heads/main && \
tar -xzf "$tmp/amai.tgz" -C "$tmp" && \
rm -rf "$clone_dir" && \
mkdir -p "$(dirname "$clone_dir")" && \
mv "$tmp/amai-main" "$clone_dir" && \
cd "$clone_dir"
```

### 2) Установить Amai

`VS Code` / `Codium`:

```bash
./scripts/install_amai.sh --client vscode --stack-profile default --yes
```

Любой MCP-клиент через `generic`:

```bash
./scripts/install_amai.sh --client generic --stack-profile default --yes
```

Если локальный stack не нужен, добавьте `--skip-stack`.

Если managed clone уже есть и его нужно обновить перед install:

```bash
./scripts/install_from_github.sh --client vscode --stack-profile default --yes
```

### 3) MCP snippet

После `--client generic` готовый snippet лежит в:

```text
~/.local/share/amai/repo/tmp/onboarding/generic-mcp.json
```

Минимальный MCP config выглядит так:

```json
{
  "mcpServers": {
    "amai": {
      "command": "/abs/path/to/amai/scripts/run_mcp_stdio.sh",
      "cwd": "/abs/path/to/amai",
      "args": []
    }
  }
}
```

Ключевой контракт простой:

- `command` указывает на `scripts/run_mcp_stdio.sh`
- `cwd` указывает на корень установленного repo
- клиент запускает именно установленный repo, а не случайную временную директорию

### 4) Быстрая проверка

```bash
cd "${HOME}/.local/share/amai/repo"
./scripts/run_mcp_stdio.sh </dev/null >/dev/null 2>&1 || true
```

Если клиент видит сервер `amai` и может вызвать tools, MCP path живой.

## Remove

Обычное отключение клиента и runtime-artifacts:

```bash
~/.local/share/amai/repo/scripts/remove_amai.sh --client vscode
```

Жесткий purge хоста для `Amai` + `VS Code/Codium` следов:

```bash
~/.local/share/amai/repo/scripts/purge_amai_vscode_host.sh
```

`purge_amai_vscode_host.sh` удаляет пользовательские и системные следы агрессивно. Это не обычный uninstall.

## Где дальше читать

- Полный MCP/install walkthrough: [docs/MCP_INTEGRATION.md](docs/MCP_INTEGRATION.md)
- Целостная архитектура Amai и взаимосвязи памяти: [docs/AMAI_SYSTEM_OVERVIEW.md](docs/AMAI_SYSTEM_OVERVIEW.md)
- Текущая архитектура Graph Core, вычислений и ресурсов: [docs/GRAPH_CORE_COMPUTE_AND_ADAPTIVE_RESOURCE_MODEL_20261113.md](docs/GRAPH_CORE_COMPUTE_AND_ADAPTIVE_RESOURCE_MODEL_20261113.md)
- Фактическое состояние реализации и открытые worklines: [docs/IMPLEMENTATION_STATUS.md](docs/IMPLEMENTATION_STATUS.md)
- Изоляция стадий, проверок и разрешений: [docs/IMPLEMENTATION_GATES.md](docs/IMPLEMENTATION_GATES.md)

Актуальные Graph Core design/audit artifacts ведутся отдельно в `/home/art/amai-workbench/notes/`.
На 2026-11-12 текущий кандидат формальной модели base+delta publication —
`/home/art/amai-workbench/notes/H3_GRAPH_CORE_DELTA_PUBLICATION_FORMAL_ORACLE_PLAN_R6_20261112.md`
(SHA-256 `4cc48807415a40e4e737c7e407f3d8a30dc8d2215e8afe50124b10d7322098af`; mode 0600; 3,910 lines / 264,686 bytes).
R6 сохраняет точный 218,015-byte reviewed R5 prefix; содержит 55 invariants / 55 properties, все properties NOT_RUN.
Architect disposition допускает R6 только к независимому H1/H2/H3 exact-hash post-audit; delivery/ACK не доказывает выполнение аудита.
R6 не доказывает реализацию и не разрешает source/DB/runtime changes. Disposition:
`H3_GRAPH_CORE_DELTA_PUBLICATION_FORMAL_ORACLE_R6_ARCHITECT_DISPOSITION_20261112.md`.
R5 audit lineage caveat: H1/H2/H3 reviewed only SHA-256 `43a9cba2115cc6a79e5849cf900d64b24a3112c0f210ede7e86d160bc22b09c7`, 3,008 lines / 218,015 bytes. The same R5 path later acquired an extra 1,060-byte / 11-line suffix; its current full SHA is `1b58baec4222c8212ccec61dc811e552ad46dbfdeafb6f76c8f4b4d33c50545c`. That suffix was not within the reviewed PRE/POST and is not retroactively treated as audited. R6 preserves the original reviewed prefix exactly.
Frozen R5/R4/R3 remain historical predecessors and must not be edited. R4 SHA-256 `3166dd93225e330ec7b9d8bd36b0c2b567c9d763a28069f4c2fed206ff89bc64`.
Исследовательская база для этого направления: `/home/art/amai-workbench/notes/GRAPH_CORE_DOD_PRIOR_ART_20261112.md`
(SHA-256 `d750b768e2afd31f61c1f1aeb5b41c056ab336d0c99756932f7f68490b4bfa48`).
Она содержит prior-art по динамическим графам, producer/consumer replay и GraphBLAS deferred execution;
её benchmark ratios не являются целевыми бюджетами Amai.

## License

`PolyForm Noncommercial 1.0.0`
Текст лицензии: [LICENSE](LICENSE)


## Graph Core formal oracle R6 — current candidate (2026-11-12)

- Workbench target: `/home/art/amai-workbench/notes/H3_GRAPH_CORE_DELTA_PUBLICATION_FORMAL_ORACLE_PLAN_R6_20261112.md`.
- SHA-256: `4cc48807415a40e4e737c7e407f3d8a30dc8d2215e8afe50124b10d7322098af`; 3,910 lines / 264,686 bytes; regular mode0600.
- Exact reviewed R5 parent prefix: 218,015 bytes, SHA-256 `43a9cba2115cc6a79e5849cf900d64b24a3112c0f210ede7e86d160bc22b09c7`; R6 preserves it byte-for-byte.
- R6 carries 55 invariants / 55 properties: StageGroup/CompleteGroup/ApplyGroup control coverage; canonical capability-map revision; exact cancel request receipt; delivery-attempt/outcome transitions; sealed nested TenantVisibleResult schemas.
- Architect disposition: `H3_GRAPH_CORE_DELTA_PUBLICATION_FORMAL_ORACLE_R6_ARCHITECT_DISPOSITION_20261112.md`, SHA-256 `2711cf4750cccd6dd063922d7d6453612a1ad2a4062c4b27163ebf12d0eb67fb`.
- R6 is accepted only as a candidate for H1/H2/H3 exact-hash post-audits. All properties remain NOT_RUN. No source/DB/runtime/implementation/release authority.
- H2 R6 post-audit received: P0=0/P1=0/P2=1/P3=1. A-01..A-05 accepted at model level; remaining P2 concerns non-recoverable/ambiguous DeliveryOutcomeValue.UNKNOWN semantics; P3 SRE budgets remain UNKNOWN/NOT_MEASURED. H2 report SHA-256 `2f321e3f84f0080bb70e023dbb18d049e2a72702797a080d249190ef24a02e0d`.
- H1 R6 request is ACKed but its chat is currently idle (0 connections), checkpoint still references R5, and its single status-nudge is queued for the next attached conversation of the same permanent identity. H3 R6 correctness post-audit is complete: P0=0/P1=0/P2=1/P3=1; PRE=POST exact. P2 clarifies INV-052 current-operation scope; P3 removes duplicate R6 enum constructors. H2 has a separate delivered design-only continuation on the same P1 task to formalize the UNKNOWN/PENDING delivery correction for R7.
- R5's later 1,060-byte suffix is outside its three reports' reviewed PRE/POST fingerprint; this lineage caveat is documented in R6 §50. R5/R4/R3 remain historical predecessors; all parent reports are retained.
