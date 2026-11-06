# Amai: автоматическое обслуживание и индексация

## Что должно работать постоянно

- `amai-stack.service` — локальные зависимости (PostgreSQL/Qdrant и остальная конфигурация стека).
- `amai-observe.service` — HTTP-панель и observability.
- `amai-maintenance.service` — независимый фоновый worker: индексация кода, извлечение памяти, консолидация, анализ трендов, разрешение карантина и очистка.
- Для запуска без интерактивного входа пользователя должен быть включён systemd lingering (`loginctl show-user art -p Linger`). Служба обслуживания требует `amai-stack.service`.

Проверка статуса:

```bash
systemctl --user status amai-stack.service amai-observe.service amai-maintenance.service
systemctl --user show amai-maintenance.service -p ActiveState -p SubState -p MainPID -p NRestarts -p CPUQuotaPerSecUSec -p CPUWeight -p Nice
journalctl --user -u amai-maintenance.service -n 100 --no-pager
```

## Настройки

`config/maintenance.toml` содержит интервалы фоновых задач и максимальное время их выполнения.

`config/code_index_maintenance.toml` управляет индексацией отдельно, чтобы откат на старую версию не ломался из-за неизвестных полей в основном расписании:

- `batch_files = 5` — глобальный лимит изменённых файлов на один проход; небольшие пакеты возвращают управление другим задачам и дают соседним проектам регулярный слот. Файл размером от 512 КиБ получает отдельный проход: этот порог выровнен с лимитом tree-sitter анализа и не позволяет тяжёлому fallback-файлу занимать весь обычный пакет; предшествующий набор небольших файлов обрабатывается отдельным пакетом;
- `full_reconcile_interval_seconds = 21600` — полная сверка каждые 6 часов;
- `watch_poll_seconds = 60` — период проверки изменений в индексируемых деревьях; observer считает metadata fingerprint, а не embeddings. Интервал выровнен с 60-секундным циклом индексации, чтобы не обходить всё дерево четыре раза за один проход; обнаружение изменений может задержаться до минуты.
- `[allowed_symlink_roots]` — только явно подтверждённые канонические цели для корней, заданных через symlink. Таблица намеренно пустая. Владелец описывает желаемую роль Art как изолированной staging-копии Chimera, однако локальные исторические данные показывают, что старая запись Art была самостоятельным кодовым проектом (`packages/art-i18n`, `tools/vscode/art-doc-stamp-guard`, `apps/art-shell` и собственные Art/RegArt checklists). 21 мая 2026 путь `/home/art/Art` уже отсутствовал, и агент создал symlink на `/home/art/Archives/VPN/chimera-pq` только чтобы восстановить путь, по которому Amai искал continuity. Полный старый Art-код не найден в домашней папке, корзине или локальных резервных копиях; найден только неполный cold-benchmark fixture. 24 октября 2026 небезопасный symlink `/home/art/Art` удалён (удалена только ссылка, целевой репозиторий не затронут), чтобы Art не указывал на production Chimera. Регистрация и историческая память Art сохранены; пока каталог не восстановлен, индексатор пропускает недоступный корень. По решению владельца отдельная Git staging-копия сейчас не создаётся; её создание откладывается до начала работы над этим проектом. Не разрешать symlink alias и не перенаправлять Art на настоящий репозиторий Chimera.

**Chimera root repair (2026-10-24):** `ami.projects.chimera.repo_root` restored from the erroneous archive parent `/home/art/Archives/VPN` to the exact previously registered Git root `/home/art/Archives/VPN/chimera-pq`. The child is now the only `project_repo_roots` binding for Chimera (`primary`). The parent was subsequently removed as a `relocated_from` alias because ancestor matching would otherwise resolve sibling backup/recovery paths to Chimera. Two full production DB dumps were verified with `pg_restore -l`: before the root migration, `/home/art/sysadmin-backup/2026-10-24/agent_memory_index_pre_chimera_root_repair.dump` (SHA-256 `b9cac38ddc30d23651eea6938a7fb3d53e885042a8121441c4187b45fc7c2385`); before removing the overly broad parent alias, `/home/art/sysadmin-backup/2026-10-24/agent_memory_index_pre_chimera_parent_alias_cleanup.dump` (SHA-256 `c3054d69904a9a00b95723bb5b9ebb6fe187b1cbe34f5166c3b8c6d168b89e16`). The guarded transactions changed only the project root binding metadata; project IDs, namespaces, memory records, code documents, vectors and source files were not deleted. This narrows indexing and path resolution to the real repository instead of sibling backup/recovery trees.

Базовый `amai-maintenance.service` объявляет `CPUQuota=1600%`, пониженный CPU-приоритет (`Nice=5`) и низкий приоритет дискового ввода-вывода. Однако эффективная настройка этого хоста переопределена пользовательским systemd drop-in `~/.config/systemd/user.control/amai-maintenance.service.d/50-CPUQuota.conf`: `CPUQuota=300%`. Сверяй именно `systemctl --user show amai-maintenance.service -p CPUQuotaPerSecUSec -p CPUWeight -p Nice`; значение в unit-файле само по себе не доказывает эффективный лимит. Текущие read-only замеры показывали до ~300% CPU при 24 логических CPU и низком общесистемном CPU/iowait pressure, поэтому лимит 300% сохранён: он допускает многопоточную работу ONNX, но ограничивает фоновую долю интерактивного ПК. Повышать его следует только по измерениям после ускорения очереди, а не автоматически до базовых 1600%. При остановке основной worker выставляет флаг завершения, а отдельный индексатор заканчивает текущий ограниченный пакет и присоединяется (`join`) до выхода процесса. `TimeoutStopSec=900s` даёт время завершить пакет и закрыть межсистемные записи согласованно.

## Состояние и прогресс

Все служебные статусы хранятся в `state/maintenance/`:

- `worker.json` — heartbeat основного worker;
- `filesystem-observer.json` — heartbeat независимого наблюдателя и число отслеживаемых корней;
- `jobs/automatic_code_index_refresh.json` — старт/окончание прохода, успехи, ошибки и превышение дедлайна;
- `code-index-inventory.json` — время последней полной сверки, курсор проекта для честного распределения лимита между проектами и список пропущенных корней;
- `code-index-queues/*.manifest.json` — неизменяемый снимок индексируемых путей и изменённых файлов для одной полной сверки;
- `code-index-queues/*.cursor.json` — сохранённая позиция в очереди и признак завершения пространства project/namespace.

Индексатор работает в отдельном потоке со своим Tokio runtime и переиспользует один embedder в пределах жизненного цикла worker, а не создаёт ONNX-сессию заново на каждом коротком catch-up-проходе. Текст embedding-входов копируется ограниченными блоками до 64 чанков, а разобранная запись документа передаётся в этап публикации без второй полной копии `AnalyzedFile`. Поэтому синхронный CPU-инференс ONNX не блокирует таймеры извлечения памяти, консолидации, карантина и heartbeat наблюдателя. Ограничение по числу чанков само по себе не гарантирует жёсткий байтовый лимит для единственного аномально большого чанка; такой профиль остаётся отдельным критерием chunking-работы. В начале полной сверки он один раз строит снимок путей и хешей, сохраняет очередь изменённых файлов, а затем обрабатывает ограниченные пакеты из сохранённой очереди. Между пакетами он не обходит и не хеширует заново всё дерево; после перезапуска снимок и курсор восстанавливаются с диска. При следующей плановой полной сверке создаётся новое поколение снимка. Устаревшие документы удаляются только после последнего пакета и повторной проверки того, что пути из снимка всё ещё существуют и пригодны для индексации. Для обычных изменений, замеченных наблюдателем, используется отдельный инкрементальный проход. Курсор проекта сохраняется после каждого прохода и вращает порядок проектов — один постоянно изменяемый репозиторий не должен бесконечно занимать весь глобальный лимит.

Проверка статуса задач:

```bash
cat state/maintenance/worker.json
cat state/maintenance/filesystem-observer.json
jq . state/maintenance/jobs/automatic_code_index_refresh.json
cat state/maintenance/code-index-inventory.json
```

## Проверка установки и выпуска

```bash
./scripts/proof_stack_autostart.sh
systemd-analyze verify ~/.config/systemd/user/amai-stack.service ~/.config/systemd/user/amai-maintenance.service
```

`./scripts/amai_release.sh` выполняет проверки сборки и регрессионные гейты, собирает release-бинарник, проверяет MCP `tools/list`, атомарно переключает `~/.local/share/amai/current`, перезапускает включённые службы и проверяет heartbeat maintenance-worker и filesystem-observer. При провале health-check выполняется откат на предыдущую версию. Старые каталоги релизов автоматически не удаляются, чтобы не разрушить возможность ручного отката.

## Пропущенные корни

Если проект зарегистрирован, но его каталог отсутствует, либо symlink указывает не на явно разрешённую каноническую цель, индексация не должна молча менять привязку. Такие проекты перечисляются в журнале и `skipped_project_roots` внутри `code-index-inventory.json`. Восстановить каталог или проверить его назначение нужно отдельно; после появления корня observer поставит его в очередь, а полная сверка повторится по расписанию.
