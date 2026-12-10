modified_at: 2026-03-26 06:30 MSK
Ручная сверка guide/docs: 2026-03-26 06:30 MSK

# MCP Integration

Этот документ объясняет подключение `Amai` простыми словами.

## Быстрый старт: любой MCP-клиент (Generic)

Если ваше приложение поддерживает `MCP`, но его нет в списке “из коробки” (`vscode`, `cursor`, `codex`, `continue`, `cline`, `claude-code`, `hermes`, `openclaw`), используйте `generic`:
`codex` в этом списке — это только имя клиентской интеграции, а не ограничение по модели или поставщику.

1) Materialize repo:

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

2) Установить `Amai` и сгенерировать snippet:

```bash
./scripts/install_amai.sh --client generic --stack-profile default --yes
```

3) В установленном repo взять готовый snippet:

- файл: `~/.local/share/amai/repo/tmp/onboarding/generic-mcp.json`
- он содержит параметры для `stdio` MCP server (`command`, `cwd`, `args`).

4) Вставить snippet в конфиг вашего приложения в том формате, который оно ожидает.

Самые частые форматы MCP-конфигов:

- формат вида `mcpServers`:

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

- формат вида `mcp.servers`:

```json
{
  "mcp": {
    "servers": {
      "amai": {
        "command": "/abs/path/to/amai/scripts/run_mcp_stdio.sh",
        "cwd": "/abs/path/to/amai",
        "args": []
      }
    }
  }
}
```

Если ваш клиент умеет импортировать “один сервер” без обёртки — используйте содержимое `generic-mcp.json` как есть.

## Модель Tier-1 / Tier-2

Amai разделяет клиентов по тому, умеет ли клиент самостоятельно потреблять startup-инструкции без ручной вставки prompt-а:

- **Tier-1** — live client/session proof подтвердил, что новая рабочая поверхность сама вызывает `amai_continuity_startup` перед содержательной работой. Наличие managed artifact и успешный прямой вызов Amai сами по себе для Tier-1 недостаточны.
- **Tier-2** — клиент не потребляет MCP-инструкции автоматически; требуется одноразовая затравка в system prompt. Для таких клиентов Amai генерирует файл `tmp/onboarding/generic-amai-system-prompt.txt` — это компактная seed-инструкция, которую нужно вставить в system prompt клиента. Seed уже содержит правило stale/fresh reconcile: после успешного MCP startup проверять runtime artifact `.amai/continuity/project-chat-startup-state.json`, при дрейфе делать локальный reconcile через `./scripts/continuity_startup.sh --repo-root <project> --namespace continuity --json` и продолжать только от свежего локального payload.

| Клиент | Управляемый startup artifact | Текущий tier | Примечание |
|--------|------------------------------|--------------|------------|
| `vscode` | `.github/instructions/amai-continuity-startup.instructions.md` | 2 | managed artifact и прямой Rust startup проверены; live client/session proof отсутствует |
| `cursor` | `.cursor/rules/amai-continuity-startup.mdc` | 2 | кандидат в Tier-1 |
| `codex` | managed block в `AGENTS.md` | 2 | кандидат в Tier-1 |
| `continue` | `.continue/rules/amai-continuity-startup.md` (`alwaysApply: true`) + `.continue/mcpServers/amai.json` | 2 | managed rule и MCP config; live client/session proof отсутствует |
| `cline` | `.clinerules/amai-continuity-startup.md` + `~/.cline/data/settings/cline_mcp_settings.json` | 2 | managed project rule и MCP config; live client/session proof отсутствует |
| `claude-code` | managed block в `CLAUDE.md` | 2 | кандидат в Tier-1 |
| `hermes` | `.hermes.md` + sticky profile | 2 | managed artifact и прямой Rust startup проверены; live client/session proof отсутствует |
| `opencode` | managed block в `AGENTS.md` + `.opencode/plugins/amai-continuity.js` session hook | 1 (bounded: headless session-created hook) | `proof_client_auto_startup_opencode_live.sh`: реальная OpenCode 1.17.18 server session через локальный API; session ID совпал с ExecCtl lease owner; disabled-marker negative control прошёл. Interactive GUI/TUI не сертифицирован |
| `kimi-code` | managed block в `AGENTS.md` + `.kimi-code/mcp.json` + `~/.kimi-code/config.toml` `[[hooks]]` SessionStart hook | 2 | managed artifact и synthetic SessionStart dispatcher proof проверены (`proof_client_auto_startup_kimi_code.sh`); CLI `kimi`/`kimi-code` отсутствует на текущем host, поэтому native live session proof не выполнен |
| `openclaw` | `.openclaw/AGENTS.md` + project agent | 2 | кандидат в Tier-1 |
| `claude-desktop` | `tmp/onboarding/claude-desktop-amai-startup.md` | 2 | manual snippet |
| `generic` | `tmp/onboarding/generic-amai-startup.md` + `generic-amai-system-prompt.txt` | 2 | всегда Tier-2 по дизайну — затравка в system prompt |

Tier присваивается не по наличию managed artifact и не по прямому вызову Rust CLI. Для Tier-1 нужен live client/session proof, который запускает реальный клиент и доказывает создание runtime-артефакта без ручного вызова Amai. До такого доказательства клиент остаётся Tier-2.

### Phase C: client-agnostic stale/fresh reconcile

Начиная с Phase C все managed startup artifacts содержат единое правило pre-reply reconcile:
1. Перед каждым содержательным ответом вызвать `amai_continuity_startup`.
2. После любого успешного MCP startup проверить runtime artifact `.amai/continuity/project-chat-startup-state.json`.
3. При обнаружении stale/дрейфа — один раз запустить локальный reconcile `./scripts/continuity_startup.sh --repo-root <project> --namespace continuity --json` и продолжить только от свежего локального payload.
4. Reconnect helper (`./scripts/reconnect_local.sh --client <client>`) остаётся только диагностическим fallback на случай повторного transport/runtime failure.

Для Tier-2 клиентов model вызывает startup по system-prompt seed, поэтому даже если клиент не умеет `initialize.instructions`, первая user-visible реплика не должна начаться без свежего continuity payload.

## Что это даёт

Через `MCP` клиент подключается не к целому репозиторию напрямую, а к уже подготовленному внешнему инструменту.

На практике это значит:
- `Amai` сам держит индекс, retrieval и изоляцию проектов;
- IDE или ИИ-клиент не обязаны читать весь проект целиком;
- агент может просить у `Amai` готовый context pack и measured token benchmark.
- агент может просить и накопительный token report:
  - за текущую сессию;
  - за окно лимита;
  - за всё время.
- тот же token report теперь несёт и честный `agent_cycle` lower bound:
  - не как “полный счёт всей сессии”;
  - а как подтверждённую нижнюю границу measured части цикла.

## Это режим "скачал и всё"?

Почти, но пока не на 100%.

Сейчас правильная честная формулировка такая:
- один раз пройти onboarding;
- один раз дать клиенту готовый MCP config;
- дальше пользоваться как обычным внешним инструментом.

То есть это уже не режим “каждый запуск всё руками”, а режим “один раз настроил и потом работаешь”.

Для `VS Code` путь теперь максимально короткий.

Linux и macOS:

```bash
./scripts/install_amai.sh
```

Windows PowerShell:

```powershell
.\scripts\install_amai.ps1
```

Windows CMD:

```bat
scripts\install_amai.cmd
```

Самый человеческий путь теперь:
- запускается одна команда;
- она сначала проверяет машину;
- показывает два профиля установки;
- если видит несколько подходящих клиентов, показывает их и даёт выбрать нужный;
- даёт выбрать `1` или `2`;
- если профиль плохой, показывает `ПРЕДУПРЕЖДЕНИЕ`;
- только потом просит написать `ДА`;
- после этого делает install path под выбранный режим.
- если потом захотите отключить `Amai`, используйте `./scripts/remove_amai.sh`.

Если auto-detect промахнулся, всегда можно явно указать клиента:

```bash
./scripts/install_amai.sh --client vscode
./scripts/install_amai.sh --client cursor
./scripts/remove_amai.sh --client codex
```

Если клиент должен работать через дешёвый удалённый VPS, появился отдельный короткий путь:

```bash
./scripts/onboard_lite_vps.sh --client vscode
```

Это не “магическая оптимизация”.
Это честный профиль `lite_vps`, который заранее предупреждает:
- такой сервер подходит для remote MCP, smoke и demo;
- но не для наших рекордных benchmark-цифр.

После этого обычно остаётся:
- сделать `Reload Window`;
- проверить, что MCP server виден клиенту.
- после локальной установки stack поднимается через managed `systemd --user` unit `amai-stack.service`, поэтому ручной `./scripts/bootstrap_stack.sh` не нужен при старте user manager;
- unattended/headless boot без входа пользователя пока не считается доказанным: для этого нужен отдельный `linger`/system-service режим и proof.
- proof-refresh 2026-04-25 подтвердил этот bounded contract через `proof_stack_autostart.sh`, `proof_bootstrap_volume_dirs.sh` и `proof_onboarding.sh`; reboot/headless guarantee не добавлялся.

Отдельно важно:
- локальный compatibility entrypoint `memory` теперь тоже может быть Amai-backed;
- если install шёл локально, `memory mcp` должен запускать именно `Amai`, а не старый внешний bridge;
- в локальном `~/.codex/config.toml` можно использовать:
  - `command = "memory"`
  - `args = ["mcp"]`

В финальном выводе установки теперь видно:
- версию и ревизию `Amai`;
- какой клиент выбран;
- почему он выбран;
- какие ещё клиенты были найдены;
- живые метрики машины и stack;
- token savings из последнего measured benchmark, если они уже есть.
- адрес human dashboard, где уже видны три реальные live-метрики:
  - текущая сессия;
  - рабочее окно;
  - всё время.
- команду для human dashboard и адрес, где его открыть в браузере.

Отдельно важно:
- human dashboard не заменяет MCP;
- это просто самый понятный способ глазами увидеть пользу `Amai`;
- MCP при этом остаётся каналом, через который IDE и ИИ-клиент реально обращаются к инструменту.
- launcher `scripts/run_mcp_stdio.sh` и `scripts/run_mcp_stdio.ps1` теперь correctness-first:
  если на машине есть `cargo`, MCP server поднимается через `cargo run --release --quiet -- mcp serve`,
  чтобы новая чистая рабочая сессия не цепляла устаревший `target/release/amai` после свежих code changes.
- launcher stdout до первого JSON-RPC ответа обязан оставаться чистым; startup diagnostics пишутся в log/stderr,
  иначе MCP клиент может принять debug строку за protocol payload.

Для других клиентов логика теперь тоже стала проще:
- `Cursor`
  - onboarding по умолчанию пишет config в user-scope path;
  - и отдельно materialize-ит project rule file `.cursor/rules/amai-continuity-startup.mdc`;
- `Codex`
  - onboarding по умолчанию пишет config в user-scope path;
  - startup теперь materialize-ится как bounded managed block внутри project `AGENTS.md`;
  - `Amai` не переписывает весь rule file: он обновляет только marker-bounded startup block;
- `Hermes`
  - onboarding по умолчанию пишет config в `~/.hermes/config.yaml`;
  - MCP server materialize-ится в секции `mcp_servers`;
  - startup теперь materialize-ится в Hermes-native project context файле `.hermes.md`;
  - `.hermes.md` и managed profile `SOUL.md` теперь materialize-ятся как compact contract-pointer, а не как длинная копия полного startup-law;
  - onboarding дополнительно materialize-ит dedicated project-bound Hermes profile и делает его sticky default, чтобы `amai_continuity_startup` подхватывался даже если Hermes стартует не из repo `cwd`;
- `OpenClaw`
  - onboarding по умолчанию пишет config в `~/.openclaw/openclaw.json`;
  - MCP server materialize-ится в секции `mcp.servers`;
  - startup теперь materialize-ится в repo-local `.openclaw/AGENTS.md`;
  - onboarding дополнительно регистрирует отдельный OpenClaw agent, который указывает именно на этот repo-local project scope, не трогая shared global scope;
- `Claude Code`
  - onboarding пишет project-local `.mcp.json`;
  - startup теперь materialize-ится как bounded managed block внутри project `CLAUDE.md`;
- `Claude Desktop`
  - пока получает generated file для ручного импорта.

Отдельно важно:
- launcher platform теперь можно выбирать явно;
- это позволяет честно генерировать config не только под Linux/macOS shell path, но и под Windows launchers.

И ещё один важный сдвиг:
- MCP contour теперь materialize-ит не только retrieval tools, но и отдельный startup tool
  `amai_continuity_startup`;
- для него есть парный prompt `amai-continuity-startup`;
- onboarding теперь ещё и честно различает:
  - где startup уже instruction-backed;
  - где пока есть только manual snippet;
  - где автоматический runtime contour ещё не materialized.

То есть truthful правило теперь такое:
- `VS Code` получает managed project instruction file
  `.github/instructions/amai-continuity-startup.instructions.md`;
- `Cursor` получает managed project rule file
  `.cursor/rules/amai-continuity-startup.mdc`;
- `Codex` получает instruction-backed startup через managed append-block в `AGENTS.md`;
- `Hermes` получает auto-written MCP config в `~/.hermes/config.yaml`, compact managed startup через `.hermes.md` и sticky project-bound profile, который тянет тот же startup path по умолчанию;
- `OpenClaw` получает auto-written MCP config в `~/.openclaw/openclaw.json`, managed startup в `.openclaw/AGENTS.md` и отдельный project-bound agent/project registration;
- `Continue` получает workspace MCP config в `.continue/mcpServers/amai.json` и always-applied startup rule в `.continue/rules/amai-continuity-startup.md`;
- `Cline` получает MCP entry в `~/.cline/data/settings/cline_mcp_settings.json` (или в абсолютном пути из `CLINE_MCP_SETTINGS_PATH`) и managed startup rule в `.clinerules/amai-continuity-startup.md`;
- `Claude Code` получает instruction-backed startup через managed append-block в `CLAUDE.md`;
- `Claude Desktop` и `Generic` пока получают только сгенерированный snippet.

## Минимальные шаги

1. Самый простой путь

```bash
./scripts/install_amai.sh --client vscode
```

2. Если нужен ручной путь, вместо onboarding можно сделать всё отдельно:

```bash
./scripts/bootstrap_stack.sh
cargo build --release
```

3. Сгенерировать config snippet для своего клиента

```bash
./target/release/amai mcp config --client vscode
./target/release/amai mcp config --client cursor
./target/release/amai mcp config --client claude-code
./target/release/amai mcp config --client claude-desktop
./target/release/amai mcp config --client codex
./target/release/amai mcp config --client continue
./target/release/amai mcp config --client cline
./target/release/amai mcp config --client hermes
```

Если нужен Windows launcher:

```bash
./target/release/amai mcp config --client cursor --launcher-platform windows-powershell
./target/release/amai mcp config --client codex --launcher-platform windows-cmd
```

Если `Amai` уже стоит на удалённом Linux/VPS-host, можно сгенерировать `ssh`-launcher вместо локального runner:

```bash
./target/release/amai mcp config \
  --client vscode \
  --ssh-destination ops@example-host \
  --remote-repo-root /srv/amai
```

Если хочется совсем короткий путь без ручной сборки snippet:

```bash
./scripts/onboard_remote_client.sh \
  --client vscode \
  --ssh-destination ops@example-host \
  --remote-repo-root /srv/amai
```

Тот же `remote_ssh` contour поддерживается и для остальных managed clients:
- `Cursor`
- `Codex`
- `Claude Code`
- `Hermes`
- `OpenClaw`

4. Если onboarding уже запускался, часть этой работы уже сделана автоматически.

После этого для новой чистой рабочей сессии правильная логика такая:
После этого для новой чистой рабочей сессии правильная логика такая:
- сначала вызвать `amai_continuity_startup` для текущего проекта;
- только потом, если нужен дополнительный retrieval, вызывать `amai_context_pack`;
- не перескакивать сразу к retrieval, если continuity ещё не поднята.

Если onboarding пишет managed startup artifact, это теперь видно прямо в финальном выводе:
- статус `Startup contract для клиента`;
- путь до startup artifact;
- truthful признак `Auto-start readiness`.

## Как отключить клиента обратно

Теперь lifecycle симметричный:
- можно не только подключить `Amai`;
- можно и убрать его из клиентского конфига одной командой.

Примеры:

```bash
./scripts/disconnect_local.sh --client vscode
./scripts/disconnect_local.sh --client cursor
./scripts/disconnect_local.sh --client codex
```

Если после удаления config оказался пустым, `Amai` умеет честно убрать и сам пустой файл.

## Что это значит для Windows и macOS

`MCP` как стандарт не привязан к одной ОС.
Поэтому:
- `VS Code` на Windows и macOS можно подключать к `Amai`;
- вопрос упирается не в стандарт, а в launcher path и install contour.

Текущий baseline теперь умеет:
- Linux/macOS shell launcher;
- Windows `cmd`;
- Windows `PowerShell`.

Это ещё не полный polished cross-platform installer, но это уже реальный materialized шаг, а не обещание на будущее.

Отдельно для удалённого режима:
- `Amai` можно держать на Linux/VPS;
- клиент на Windows/macOS может запускать его через `ssh`;
- в этом режиме MCP остаётся `stdio`, просто transport идёт поверх `ssh`, а не через локальный shell runner;
- это безопаснее, чем выставлять `PostgreSQL/Qdrant/NATS/S3` наружу напрямую.

Для такого режима достаточно:
- чтобы `Amai` уже был поднят на удалённой машине;
- чтобы клиент умел выполнять `ssh user@host`;
- чтобы вы знали путь до repo на сервере, например `/srv/amai`.
- если хотите автоматическую запись клиентского конфига, используйте `scripts/onboard_remote_client.sh`;
- если нужен только snippet без записи файла, используйте `amai mcp config`.

## Почему клиентский config маленький

Клиент не должен хранить:
- PostgreSQL DSN;
- S3 credentials;
- Qdrant URL;
- NATS URL.

Вместо этого клиент запускает только:
- `scripts/run_mcp_stdio.sh`
- или `ssh user@host 'cd /srv/amai && ./scripts/run_mcp_stdio.sh'`

Этот runner:
- подтягивает `.env`;
- стартует `amai mcp serve`;
- не заставляет пользователя вручную дублировать внутренние настройки стека.

## Что клиент получает через MCP

Сейчас доступны:
- `amai_list_projects`
- `amai_list_namespaces`
- `amai_stack_preflight`
- `amai_benchmark_coverage`
- `amai_context_pack`
- `amai_token_benchmark`
- `amai_token_report`
- `amai_memory_matrix`
- `amai_observe_snapshot`
- `amai_warm_cache`
- `amai_memory_remember` — сохранить устойчивый факт/решение/предпочтение (карточка памяти с provenance; `derivation_kind=extract`, не защищена от забывания);
- `amai_memory_recall` — найти сохранённое: текстовый поиск + поиск по смыслу (e5, понимает русский); использование усиливает карточку;
- `amai_memory_forget` — отозвать неверную карточку (truth_state=retracted, status=inactive; запись не удаляется, переход пишется в аудит).

Это единственные MCP-инструменты явной записи/чтения/забывания фактов. Остальные инструменты
этого списка относятся к контексту проекта, continuity, навыкам и измерениям.

### Identity and access contract for memory tools

- Every rendered MCP client configuration carries its registered `AMAI_AGENT_CODE` from
  `config/client_targets.toml`; remote SSH launch commands export the same identity before
  starting `scripts/run_mcp_stdio.sh`. Existing client config files must be re-rendered or
  re-onboarded after upgrading Amai; updating the binary alone does not rewrite them.
- The server validates the principal code against the canonical client registry before looking
  up an agent in PostgreSQL. An arbitrary existing agent cannot be impersonated by setting the
  environment variable, and a registered principal must be active in the default workspace.
- `amai_memory_remember` requires scope-specific write admission. Local private/team/project
  scopes use their identity/scope rules; `cross_project_linked` and `org_global` require an
  explicit most-specific role/team-aware `can_write` policy. The stored card provenance includes
  owner identity, team, visibility scope, sensitivity, and the computed Stage-2 policy result.
- `amai_memory_recall` uses the same principal-aware admission for PostgreSQL lexical hits,
  Qdrant candidates, and temporal context-pack retrieval. Missing or inconsistent scope metadata,
  unknown sensitivity, insufficient clearance, an unapproved cross-project relation, or an
  invalid source/target import packet fails closed.
- `amai_memory_forget` requires successful read admission plus card ownership or an explicit
  most-specific `can_delete` grant; a broad grant cannot override a more-specific denial.
- Role/team-bound read, write, and delete grants are effective only while the referenced
  `ami.agent_roles` / `ami.teams` row is active. A `team_shared` memory scope also requires an
  active caller team; a stale active policy row cannot preserve access after role/team disablement.

### Strict existing-principal mode for constrained MCP bridges

A narrowly scoped bridge which must not create identities can start the MCP process with
`AMAI_MCP_REQUIRE_EXISTING_PRINCIPAL=1`. In this mode, `ensure_mcp_memory_principal` validates
that the canonical client code is registered, that the active `default` workspace exists, and
that an existing active principal row is bound to that exact workspace. Missing, inactive, or
misbound identities are rejected; no principal INSERT is performed. Unset, empty, or `0` retains
the legacy registry-backed provisioning behavior for existing clients; any other flag value fails
closed.

A compatible server advertises this contract during MCP `initialize`:

```json
{
  "capabilities": {
    "experimental": {
      "amaiMemorySecurity": {
        "principalModeContract": "v1",
        "existingPrincipalRequired": true
      }
    }
  }
}
```

A constrained bridge must verify both fields before issuing any memory `tools/call`; absence or
mismatch means the server does not prove strict mode and must be refused. Source regression coverage
is maintained in `src/postgres/postgres_memory_access.rs::mcp_principal_mode_tests` and
`src/postgres/postgres_memory_access_tests.rs::strict_mcp_principal_mode_refuses_missing_principal_and_legacy_mode_still_provisions`.
The database-backed test checks the configured target, queries `current_database()` after connecting
and before any transaction mutation, ensures exactly one registered fixture row is deleted, and wraps
the simulated principal removal and legacy reprovisioning in a transaction. Its error path attempts
`ROLLBACK` and preserves any rollback failure in the returned error. It has been added to source but
has not been executed in this workstream; use only the canonical isolated test runner when separately authorized.

This contract only describes source changes until a canonical release has been built and its handshake verified.
Do not infer that the installed release supports the flag just because source or configuration
contains it. This documentation update is not a release or security-gate approval.

- OpenClaw disconnect falls back to Amai's targeted file-level removal only when the OpenClaw
  CLI explicitly rejects `mcp unset` with its `Config write rejected ... size-drop` guard. Other
  CLI errors remain errors; unrelated configuration values are retained by the fallback.

### CLI memory forget

The local compatibility bridge supports:

```bash
memory forget <memory-card-id> --project <project-code> --namespace continuity --reason "why this fact is no longer wanted"
```

The card ID is `ami.memory_cards.memory_card_id`, not a `memory_item_id`. The bridge resolves the
project from `--project` or the current repository, then delegates to `amai memory forget-card`.
That command uses the dedicated `memory_principals.cli` identity from
`config/client_targets.toml`; callers cannot override the principal with a CLI argument or an
environment variable. Forget is a retraction (`truth_state=retracted`, `status=inactive`) with an
audited `memory_card_transitions` row, not a physical delete. The final SQL statement rechecks
active principal, read admission, exact project/namespace scope, and card ownership or the
most-specific active `can_delete` grant while locking the card; the state transition and audit row
commit atomically. A denied, missing, stale, or cross-project card fails closed and remains
unchanged. Vector cleanup is best-effort; PostgreSQL remains authoritative for whether the card is
active.

У `amai_stack_preflight` structured output теперь даёт не один human verdict,
а две machine-readable формы:
- `preflight_report`
- `preflight_summary`

У `amai_token_report` short summary теперь тоже богаче прежнего headline-only слоя:
- retrieval KPI summary;
- и отдельный `agent_cycle` lower-bound summary,
  чтобы внешний клиент мог строить токенометрию честно, без подмены понятий.
- теперь ещё и compact contractual summary:
  - `contractual_scope_label`
  - `contractual_state`
  - `contractual_coverage_state`
  - `contractual_metering_ingest_state`
  - `contractual_lag_state`
  - `contractual_freshness_state`
  - `contractual_reconciliation_state`
  - `contractual_margin_state`
  - `contractual_blockers_summary`
  - `contractual_statement_summary`
  - `statement_export_preview`

Когда runtime честно привяжет `provider usage + rate card + infra cost profile`,
тот же `statement_export_preview` уже может нести:
- `line_item_surfaces.reconciliation_preview.drift_amount`
- `line_item_surfaces.margin_scope.customer_saved_amount_lower_bound`
- `line_item_surfaces.margin_scope.amai_infra_cost_amount`
- `line_item_surfaces.margin_scope.margin_amount`

Но это всё равно остаётся `report_only preview`, а не invoice.

Это нужно затем, чтобы клиентский слой мог показать короткий contractual state для review/audit
без парсинга полного raw `token_budget_report`.

Это нужно для внешних клиентов, которым важно понимать не только текущий health
stack-а, но и какие deployment promises вообще честно достижимы на этой машине.

У `amai_warm_cache` короткий summary теперь тоже не ограничивается сообщением
`сколько проектов прогрето`. Он показывает preview проектов и totals по
`cache_hit / exact / symbol / lexical / semantic`, а в structured output это же
лежит отдельно в `warm_cache_summary`.

У `amai_memory_matrix` structured output теперь тоже не схлопывается до одной
строки. Он отдаёт:
- полный `memory_task_matrix` payload;
- короткий `memory_matrix_summary`.

Во втором уже собраны:
- `tasks_total / tasks_passed / tasks_failed`;
- `success_rate`;
- `mean_score`;
- `p95_ms`;
- `gate_failures_count`;
- compact verdict-counts по canonical eval classes.

У `amai_benchmark_coverage` structured output теперь тоже не ограничивается
одним human summary. Он отдаёт:
- полный `benchmark_coverage` payload;
- короткий `benchmark_coverage_summary`.

Во втором уже лежат:
- `total_benchmarks`;
- `materialized / partial / mapped / next_priority / future`;
- compact summary следующих benchmark-приоритетов.

Отдельно `initialize` теперь отдаёт `amai_protocol_manifest`. Это нужно, чтобы
клиент при первом handshake видел не только список tools/prompts, но и:
- contract version;
- базовые safety laws;
- startup contract для project-scoped chat restore;
- per-tool `summary_field`, который должен появляться в structured output;
- назначение MCP prompts.

Этот startup contract теперь важен не меньше списка tools:
- canonical startup tool: `amai_continuity_startup`;
- canonical startup prompt: `amai-continuity-startup`;
- default namespace: `continuity`;
- machine-readable startup artifact:
  `.amai/onboarding/project-chat-startup-contract.json`;
- project binding для startup и retrieval всегда идет от canonical `repo_root`;
  если в дереве проекта есть вложенная папка с похожим названием, это не новый project,
  а alias/descendant hint для уже bound canonical root;
- `artifact_enforcement` внутри этого contract теперь буквально фиксирует:
  - `workspace_contract_required_before_tool_call = true`;
  - `workspace_contract_relative_path = .amai/onboarding/project-chat-startup-contract.json`;
  - `missing_or_unreadable_fail_closed = true`;
  - `sha256_mismatch_fail_closed = true`;
- before substantive work клиент обязан получить
  `continuity_startup_summary`, где уже surfaced:
  - `execctl_resume_state`;
  - `execctl_resume_contract_summary`;
  - `execctl_resume_obligation`;
  - `startup_next_action`;
  - `execctl_active_lease`;
  - `required_return_task`;
  - `required_task_set`;
  - `required_task_set_summary`.
- Graph projection is deliberately absent from this model-visible summary; it remains a separate
  shadow/operator-only surface until principal/ACL and snapshot-consistency gates pass.
- Skill procedures are also deliberately absent from model-visible `working_state_restore`:
  `skill_execution_card` and `skill_execution_card_summary` are omitted fail-closed because the
  current restore producer does not prove principal-bound admission for agent-private skills.
  Internal skill-card persistence and explicit operator/CLI review surfaces remain separate;
  they do not authorize model-visible startup disclosure. Re-enable this surface only after the
  producer uses a reader that binds the selected card to the authenticated caller principal and
  has dedicated cross-principal isolation coverage. The derived `Карточка:` line is also removed
  from both public prompt aliases (`chat_start_restore` / `delivery_surface_restore`) and from the
  persisted startup runtime artifact's `chat_start_restore.prompt_text`; the internal CLI/operator
  prompt is not changed by this public projection rule.
- тот же handshake теперь публикует и `resume_enforcement`:
  - `contract_field = execctl_resume_contract_summary`;
  - `resume_state_field = execctl_resume_state`;
  - `obligation_field = execctl_resume_obligation`;
  - `startup_next_action_field = startup_next_action`;
  - `active_lease_field = execctl_active_lease`;
  - `active_lease_owner_state_field = lease_owner_state`;
  - `previous_session_owner_value = previous_session_owner`;
  - `must_resume_required_return_task_before_unrelated_work = true`;
  - `previous_session_owner_must_follow_startup_next_action = true`;
  - `no_silent_drop = true`.

Это нужно понимать буквально:
- managed markdown/rule block больше не считается достаточным source-of-truth сам по себе;
- если project startup contract artifact отсутствует, не читается или не проходит hash-check,
  client runtime обязан fail-closed остановиться до tool call;
- `execctl_resume_obligation` существует именно затем, чтобы клиент не парсил
  human summary строку ради `required_return_task`;
- `required_return_task` теперь surfaced отдельно, чтобы client runtime видел сам return target
  как object, а не выводил его из пары `required_return_headline/next_step`;
- `required_task_set` и `required_task_set_summary` теперь тоже обязаны surfaced отдельно:
  multi-task obligation нельзя молча схлопывать до одного `required_return_task` или только до
  human summary строки;
- `chat_start_restore.prompt_text` и human-readable CLI output считаются projection/delivery
  layer: они могут показать компактную подсказку оператору, но не заменяют
  machine-readable `required_task_set`, runtime artifact и startup audit;
- `startup_next_action` существует затем, чтобы первый ход после startup был machine-readable
  и не зависел от текстового парсинга prompt/summary.
- `execctl_active_lease` существует затем, чтобы клиент видел owner-state текущей линии как object,
  а не пытался угадывать его по summary-строке.
- Graph restore (`project_task_tree`, `project_task_ledger`, `task_graph_projection_validation`)
  остаётся shadow/operator-only projection до прохождения principal/ACL и snapshot-consistency gates.
  Эти поля не входят в model-visible `continuity_startup_summary` и persisted startup runtime artifact.
  Публичный MCP summary отдаёт только ExecCtl return contract; graph-first диагностический payload
  доступен только через явно вызванный local CLI/operator path.
- если `execctl_resume_contract_summary` не `clear`, клиент не имеет права
  молча начинать unrelated work;
- если `execctl_active_lease.lease_owner_state = previous_session_owner`, клиент не имеет права
  тихо захватывать workline и обязан follow `startup_next_action` first;
- startup artifact или managed rule должны прямо говорить про
  `required_return_task`, а не только про общий restore.
- onboarding теперь materialize-ит и отдельный project JSON artifact:
  `.amai/onboarding/project-chat-startup-contract.json`;
  клиент может читать его как machine-readable source-of-truth вместо парсинга markdown/rule file.
- тот же artifact теперь pinned через `startup_contract_sha256`;
  managed startup instructions поднимают expected hash, чтобы client/runtime мог fail-closed
  при contract drift, а не продолжал работу по устаревшему startup block.
- сам `amai_continuity_startup` теперь перед чтением restore-state ещё и делает schema-sync;
  это важно затем, чтобы новый `ExecCtl` lease lane не рвал MCP startup после partial-upgrade
  на ошибке `relation ami.execctl_task_leases does not exist`.
- кроме static onboarding contract, сам startup materialize-ит dynamic runtime artifact
  `.amai/continuity/project-chat-startup-state.json`;
  там лежит machine-only `continuity_startup_summary` (ExecCtl gate + минимальные refs count/status)
  и компактный `chat_start_restore.prompt_text`; graph tree/ledger/evidence payload туда не входит.
- static startup contract теперь прямо несёт `runtime_state_artifact`, чтобы client/runtime видел:
  - какой file path ожидать;
  - какую `artifact_version` ожидать;
  - какой tool его пишет;
  - какое summary field там является source-of-truth;
  - какое top-level поле обязано доказать runtime consistency;
  - какое поле внутри runtime artifact является immediate startup gate.
- это нужно затем, чтобы supported clients и operator tooling могли проверить не только
  installation-time law, но и фактический live return contour:
  `startup_execution_gate`, `startup_next_action`, `required_return_task`, `required_task_set`,
  `required_task_set_summary`, `execctl_active_lease`.
- persisted `continuity_startup_summary` использует отдельную machine-only runtime форму:
  `required_task_refs_summary.count`, `integrity_status`, `graph_validation_status` — только
  значения для fail-closed consistency gate; task/evidence refs и graph projections исключены.
  Эти пути перечислены отдельно в `runtime_state_artifact.private_runtime_summary_fields` и не
  входят в публичные `required_summary_fields`/`restored_obligations`. Legacy tree/ledger keys
  остаются `null` ради schema compatibility.
- тот же `startup_execution_gate` теперь идёт и прямо в `continuity_startup_summary`, а не только
  в runtime artifact/fallback path.
- startup contract теперь ещё и pin-ит field-level gate semantics, чтобы клиент знал literal
  meaning без prompt-guessing:
  - `startup_execution_gate.must_follow_startup_next_action = true`;
  - `startup_execution_gate.unrelated_work_allowed = false`;
  - `startup_execution_gate.must_read_prompt_text_before_reply = true`;
  - `startup_execution_gate.required_action_kind_when_resume_required = "resume_required_return_task"`;
  - `startup_execution_gate.no_silent_drop = true`.
- поверх этого runtime artifact теперь обязан нести и
  `gate_semantics_consistent = true/false`;
  supported client не имеет права доверять `startup_execution_gate`, если это поле отсутствует
  или не равно `true`.
- managed startup instructions для supported clients теперь обязаны повторять и literal
  `workspace_runtime_state_artifact_version = "workspace-startup-runtime-state-v4"`,
  чтобы client fail-closed не только на contract hash, но и на drift runtime artifact shape.
- `amai status` теперь читает и этот runtime artifact; если он не materialized, status честно
  показывает `startup_runtime_state: not_materialized`, а если он потерял hash или required fields —
  `startup_runtime_state: startup_runtime_state_drift`.
- если нужно inspect-ить этот runtime artifact в конкретном project root, а не в самом
  `Amai` repo-root, теперь есть отдельный CLI path:
  `cargo run -- continuity startup-state --repo-root /path/to/project --json`.
- этот fallback path pinned и в startup contract: клиент может через него поднять тот же
  `startup_execution_gate`, если direct file-read неудобен.

Кроме success-shape, handshake теперь публикует и `error_contracts`. Это даёт
клиенту стабильную карту failure classes до первого сбоя, а в runtime:
- JSON-RPC errors несут `error.data.amai_error_code / amai_error_class`;
- tool-level failures в `tools/call` несут `structuredContent.error_taxonomy`.

Отдельно у каждого error class теперь есть `carrier`. Это важно, потому что
`invalid_params` может прийти и как top-level JSON-RPC error, и как `tool_is_error`
внутри `tools/call`, а клиенту нельзя угадывать transport по тексту ошибки.

Для `amai_observe_snapshot` клиент теперь получает ещё и `compatibility` слой:
- какой `compatibility_profile` активен;
- совместим ли текущий stack с поддерживаемым профилем;
- по каким сервисам есть drift или его нет.

Это привязывает live health snapshot к конкретному supported environment profile,
а не оставляет health и reproducibility раздельными мирами.

И prompts:
- `amai-onboarding`
- `amai-continuity-startup`
- `amai-context-pack`

Это помогает новому ИИ сразу понять:
- что `Amai` вообще делает;
- почему проекты нельзя смешивать;
- почему по умолчанию нужен `local_strict`.

И ещё важно:
- `Amai` не обязан показывать что-нибудь любой ценой;
- если запрос не подтверждается exact/symbol/lexical evidence, а semantic layer не даёт надёжного совпадения, MCP-клиент получает честный пустой retrieval вместо слабого шума.

## Как проверить, что MCP contour живой

```bash
./scripts/proof_mcp.sh
```

Этот proof реально:
- запускает MCP server;
- делает handshake;
- читает tools;
- читает prompts;
- вызывает `amai_continuity_startup`;
- вызывает `context pack`, `token benchmark`, `observe snapshot`.

Если этот proof зелёный, значит MCP path не остался "только на бумаге".

Proof-refresh 2026-04-25: `./scripts/proof_mcp.sh` прошёл с `proof_scope=full`,
`critical=0`, `memory_matrix_tasks_failed=0`, prompt set
`amai-context-pack / amai-continuity-startup / amai-onboarding` и token savings
`83.69098712446352%`. Это доказывает MCP handshake/runtime contract, а не live
client UX.

Отдельно для install/remove lifecycle:

```bash
./scripts/proof_client_lifecycle.sh
```

Для remote `ssh` config generation:

```bash
./scripts/proof_remote_ssh_config.sh
```

Для короткого remote onboarding path:

```bash
./scripts/proof_remote_onboarding.sh
```

Оба proof теперь идут как multi-client matrix, а не как single-client smoke:
- `proof_remote_ssh_config.sh` проверяет `VS Code`, `Cursor`, `Claude Code`, `Codex`, `Hermes` и `OpenClaw`;
- `proof_remote_onboarding.sh` проверяет тот же набор через `onboard_remote_client.sh`, включая local startup artifacts и `OpenClaw` project-bound agent/project path.

Для deployment profile preflight:

```bash
./scripts/proof_profiles.sh
```

Для короткого auto-install path:

```bash
./scripts/proof_install_auto.sh
```

## Installed clients and atomic-release MCP launcher (2026-10-23)

`./scripts/run_mcp_stdio.sh` is the development launcher: when Cargo is available it intentionally runs `cargo run --release` from that checkout. Do not point user-installed clients at an old clone and assume it will use the current atomic release.

For installed clients on this host, `scripts/run_mcp_release_stdio.sh` is the release-bound launcher. It loads the selected checkout's environment, then executes only `~/.local/share/amai/current/amai mcp serve`. If the current release binary is absent it fails closed; it does not compile or fall back to `target/release/amai` from an old checkout. This separation preserves the existing development launcher contract and its proof.

Use the current release binary's canonical config renderer so unrelated settings are merged atomically, `AMAI_AGENT_CODE` comes from the registered client manifest, and `AMAI_PROJECT_ROOT` is set explicitly for the selected checkout. Note that setting `AMAI_PROJECT_ROOT` is not by itself a separate PostgreSQL ACL/workspace identity; the memory access boundary is the registered principal and its workspace/policies.

```bash
REPO="$HOME/.local/share/amai/repo"
BIN="$HOME/.local/share/amai/current/amai"
"$BIN" mcp config --client codex \
  --command "$REPO/scripts/run_mcp_release_stdio.sh" \
  --cwd "$REPO" --project-root "$REPO" --output "$HOME/.codex/config.toml"
"$BIN" mcp config --client vscode \
  --command "$REPO/scripts/run_mcp_release_stdio.sh" \
  --cwd "$REPO" --project-root "$REPO" --output "$HOME/.config/VSCodium/User/mcp.json"
```

For a workspace-specific VS Code config, set `--cwd`, `--project-root` and `--output` to that workspace/config path deliberately. Back up user config files before re-rendering, and inspect the managed `amai` entry plus its unrelated sibling settings afterwards. Updating a config does not restart an already running client: close/reload or reconnect its MCP server before claiming the client has adopted the new config.

`./scripts/proof_mcp_release_launcher.sh` is an isolated test for release-path selection, environment/identity preservation and fail-closed behavior when the release is missing. On 2026-10-23, bounded live `initialize` + `tools/list` probes through the installed Codex and development VS Code release launchers each returned 21 tools, including `amai_memory_remember`, `amai_memory_recall` and `amai_memory_forget`. These probes establish the launcher/tools-list path, not that an interactive GUI has reconnected or that every memory policy decision is authorized.

**Identity-isolation limitation:** `config/client_targets.toml` currently registers `AMAI_AGENT_CODE` by client family, so separate VS Code-family processes (including Code and VSCodium) may share the static `amai-mcp-v1-vscode` identity. The release launcher does not solve per-installation principal isolation, and `AMAI_PROJECT_ROOT` must not be treated as an ACL boundary. Do not represent same-client instances as private/isolated until the trusted per-installation principal registry and same-client A/B isolation tests are materialized. The open priority-0 remediation is `AMAI-20261023-074c424b` in `~/amai-workbench/tools/taskctl.sh list all`.

## Workspace-bound client config and lifecycle ownership (2026-10-22)

For the continuity clients Codex, Continue, Cline, OpenCode, and Kimi Code, the Amai helper checkout and the target project are separate identities. The MCP process is launched from the Amai checkout; `AMAI_PROJECT_ROOT` identifies the selected workspace. A workspace-local config must not accidentally launch scripts relative to that workspace, and a user-global config must not be silently rebound to a second active workspace. `config/client_targets.toml` remains the canonical source for client target paths and install scopes.

Lifecycle verification evidence (2026-10-22): `scripts/proof_client_continuity_lifecycle.sh` covers OpenCode, Codex, Continue and Cline connect/reconnect/disconnect, unrelated-setting preservation, and shared-global-config conflicts. `scripts/proof_client_auto_startup_opencode_live.sh` creates a real headless OpenCode session via its local API, verifies the OpenCode session ID against the Amai ExecCtl lease owner, and checks a disabled-marker negative control without sending a model request. Kimi Code remains Tier-2 until the native CLI/session can be exercised; the synthetic dispatcher proof is not promoted to live evidence.

Client config writes are serialized by target-path locks and use same-directory atomic replacement. Existing symlinks are preserved by updating their canonical target; dangling symlinks are rejected. Existing file permissions are preserved, newly created config files default to owner-only permissions, and files not owned by the current effective user/group fail closed. Removal of a managed server entry is guarded by the recorded fingerprint of that entry, not the entire config file, so unrelated user settings can change without invalidating ownership while edits to the Amai entry stop removal.

The per-workspace lifecycle registry is stored under the private Amai client-lifecycle state root. It records the workspace root, client key, config path and canonical target, declared install scope, exact managed server-entry fingerprint, runtime artifact paths, and connected/disconnected status. A lifecycle journal serializes connect/disconnect for a given client/workspace/config identity. An unfinished transaction must be resumed before the opposite operation may proceed. OpenCode and Kimi Code use workspace-local disabled/in-progress markers; the Kimi SessionStart dispatcher selects the most-specific registered workspace and fails closed for inactive, unregistered, disabled, or in-progress workspaces.

Codex and other user-global config targets can bind only one active workspace at a time. If the registry shows another active workspace sharing the same canonical user-global config path, a new binding is rejected rather than silently redirecting both workspaces. Disconnecting a user-global target that is shared by active workspace records requires explicit `--client-wide`; this disables the shared MCP entry and marks matching records disconnected. Workspace-local targets do not accept `--client-wide`.

These controls establish atomic artifact/config lifecycle behavior and synthetic hook routing. They do not, by themselves, prove that a real client launches the hook automatically. Real-session Tier-1 status still requires observed startup from each actual client session.

`bootstrap onboarding --client-only` materializes only the selected client's config/runtime artifacts and workspace instructions. It deliberately skips local stack bootstrap, host autostart, and memory-bridge installation. It is useful for isolated client integration and recovery work, but it does not certify automatic startup in a real client session. Disconnect removes only Amai-owned configuration/runtime artifacts and does not terminate already-running client processes; reload/close the client separately if its in-memory MCP session must end.
