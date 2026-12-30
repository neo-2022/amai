# H1 — аудит безопасности и приватности Memory/WMA (R4)

**Задача:** AMAI-20261203-0d91678a  
**Назначение AWC:** 8f31edaf-1612-436b-a522-1196a7413031  
**Исполнение:** generation 1, assignmentEpoch 3  
**Контрольная версия:** R4, единственный управляющий scope-файл — notes/GRAPH_CORE_MEMORY_WMA_H1_ONLY_SOURCE_AUDIT_SCOPE_R4_20261203.md  
**Выход:** architecture-renewal/h1/319_H1_MEMORY_WMA_CURRENT_SOURCE_SECURITY_REVALIDATION_R4_20261203.md

## 1. Итоговое заключение

**Общий технический вердикт H1: MODIFY.** Разрешённые участки показывают, что у Memory/WMA уже есть существенные правильные элементы: Qdrant используется как генератор кандидатов, прямой recall выполняет PostgreSQL admission check с principal/project/namespace, чтение card-to-card relation edges проверяет права на оба endpoint, а SQL evidence layer содержит revision guard, append-only поведение и currentness view.

Эти механизмы пока не образуют доказанный end-to-end privacy/trust boundary. Ключевые пробелы находятся между проверкой доступа и финальной выдачей, в повторном использовании context-pack, в чтении relationship edges, в доверии к событиям использования памяти и в возможности обойти evidence revision guard через session-level custom setting.

**Приоритеты:** P0 — не выявлен в пределах разрешённых исходных диапазонов; P1 — 5 findings; P2 — 5 findings. Это не означает отсутствия иных P0/P1 за пределами данного H1 allowlist.

Это заключение относится только к перечисленным исходным диапазонам. Оно не является H0 architect acceptance, нормативным утверждением дизайна, реализационным разрешением, security signoff или Gate promotion. Gate 3 остаётся NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C исключена.

## 2. Scope и custody

### 2.1. Product checkout

- Root: /home/art/agent-memory-index
- Branch: main
- HEAD: 50ef0d7cb012921f4440a651682d08869f03c1b1

### 2.2. Контрольный R4 input

Файл: notes/GRAPH_CORE_MEMORY_WMA_H1_ONLY_SOURCE_AUDIT_SCOPE_R4_20261203.md

- SHA-256: a38e3aa37af5f1d4b17dbc81b449a35bfa02d89525df217f3e3f8ec6dc5026ef
- 104 LF lines; 11,263 bytes
- regular file; mode 0600; device 66306; inode 112459789; nlink 1
- PRE и POST совпали
- Прочитаны строки 1–104; offset 105 вернул пустой EOF

### 2.3. Фактический набор источников

До любого PRE/stat/hash/content access атомарно получены все 14 leases: 13 READ (R4 control + 12 product sources) и единственный WRITE для #319. Все source reads выполнены в порядке S01→S16 и только в разрешённых интервалах. Раздельные интервалы не объединялись. S10 прочитан как два отдельных диапазона 1–550 и 549–774; overlap 549–550 сохранён буквально. S07 src/memory_ranking.rs не читался; никакие другие пути/строки не открывались.

PRE и POST совпали по SHA-256, физическому числу строк, байтам, типу файла, mode, device/inode и nlink для каждого из 12 product inputs. Device у всех — 66306, nlink — 1, тип — regular file.

| ID | Путь | SHA-256 | Строки / байты | Mode / inode | Прочитанные строки |
|---|---|---|---:|---|---|
| S01 | src/mcp.rs | 2575731a1413f58d47a3206457f704ab4a056fe7c8ec46efb9c68427e2162b14 | 13679 / 538103 | 0600 / 110369549 | 5320–5450 |
| S02 | src/retrieval/retrieval_context_pack_prepare_scope.inc | 6655184947c275ca23c2177e7ea2f1002ea9873fe7a902dd3808f89c0c173cc0 | 759 / 32035 | 0664 / 110369118 | 365–525; 540–720 |
| S03 | src/retrieval/retrieval_router_scope.inc | 06beb53ebf65085e2ef3bbdabe026ebdb832775ad7c4464ebe775d31c1badcbc | 280 / 8445 | 0664 / 110369148 | 202–280; пустой EOF 281 |
| S04 | src/retrieval/retrieval_context_pack_payload.inc | 430d43b31a547310f7ed29c98ffea93cd890e9cecb664b7c74e0cc438c1342eb | 683 / 26507 | 0664 / 110369039 | 190–290; 420–450 |
| S05 | src/retrieval/retrieval_support_render.inc | 81b45df789eab448605f963cbea03f621ac3449a3487ea14338247d6c9c8a6f9 | 252 / 8752 | 0664 / 110369133 | 160–215 |
| S06 | src/memory_vectors.rs | 5c594ad117d7303520d9949c6436bef38b31a3134147f1e36b719336045c77d5 | 300 / 11920 | 0600 / 110369198 | 1–280 |
| S08 | src/postgres/postgres_memory_runtime.rs | d4fd72638205366a9e32f29578e21cefa28404a6901d2fd528acf4b48675bb64 | 3947 / 143569 | 0664 / 110369622 | 1350–1400; 3710–3830 |
| S09 | src/postgres/postgres_memory_relation_edges.rs | 5c7486ab628308522812f35798ff5c1c05efa1bbdba1eefadc8ad6ffa43ed734 | 408 / 14221 | 0664 / 110368992 | 1–408; пустой EOF 409 |
| S10 | src/postgres/postgres_memory_edges_conflicts.rs | 345564c55748c91cc465be93a8041c9f8578907f3d5ae7a2877d11aad6da13ec | 774 / 27863 | 0664 / 110377004 | 1–550; 549–774; пустой EOF 775 |
| S11 | src/postgres/postgres_evidence_graph.rs | 9909e43b9d9888518e039eb910734c67ca3ef6c5371eabb5d67a2b1e3a823458 | 1249 / 44476 | 0664 / 110371291 | 230–560; 760–810 |
| S12 | src/postgres/postgres_memory_access.rs | 4b7d544582cb94a4bb0eb55af1ab98cf87b23bbeedd12799f399092f0df55e32 | 1465 / 65895 | 0664 / 110369156 | 280–380; 940–1015 |
| S16 | sql/000_bootstrap.sql | c9071808b68fdc4e16b2fb7c698340514c1428dec49b2420a3870fe1368d8a28 | 6932 / 277362 | 0664 / 109840082 | 1640–1680; 2170–2255; 2980–3235 |

Все 12 строк таблицы имеют одинаковые PRE=POST fingerprints. У S01–S12/S16 не выполнялся file-level EOF, если после последнего разрешённого диапазона оставались запрещённые строки. Пустой EOF проверен только там, где последний разрешённый диапазон одновременно являлся концом файла: S03, S09 и S10.

Sole output #319 отсутствовал на PRE. После точного POST equality он был один раз зарезервирован через shell noclobber; резервирование создало новый пустой regular file mode 0600. #298 и все R3-generation artifacts не открывались, не statted, не hashed и не изменялись.

## 3. Вердикт по source contracts

| Источник | H1 verdict | Обоснование |
|---|---|---|
| S01 — MCP direct recall | MODIFY | PostgreSQL admission и post-candidate проверки есть; остаётся TOCTOU до выдачи, principal берётся из конфигурации процесса, touch не является receipt. |
| S02 — context-pack preparation | MODIFY | Запросы scoped по visible project/namespace и principal; обе стороны relation edge читаются через policy path. Final dispatch/cache reauthorization в прочитанных диапазонах не доказана; touch вызывается отдельно. |
| S03 — retrieval sufficiency/router helpers | ACCEPT | Рассмотренные функции определяют достаточность слоёв и причину пропуска semantic retrieval; они не являются самостоятельной границей авторизации. |
| S04 — payload compaction/cache reuse | MODIFY | Состояние same-thread replay распознаётся, relation state сериализуется; текущая principal/purpose/recipient reauthorization перед cache reuse не подтверждена этими диапазонами. |
| S05 — support rendering | MODIFY | Relation state и evidence сериализуются, однако отдельный trust state для card relation edge не присутствует в output contract. |
| S06 — Qdrant memory vectors | ACCEPT | Qdrant ограничивает кандидатов project/namespace payload и возвращает card ID/score; источник не использует Qdrant как authority. Безопасность зависит от последующего PostgreSQL admission в S01. |
| S08 — memory runtime | MODIFY | Relation-edge query авторизует оба endpoint; но не фильтрует relation_state/poisoned evidence. Access-touch обновления не scoped по principal. |
| S09 — card relation edges | MODIFY | Write path проверяет наличие, project/namespace scope, self-link и poison marker; нет отдельного principal-bound admission и trust_state, а getter по ID не содержит caller scope. |
| S10 — item edges/conflicts | MODIFY | Write path проверяет scope обоих item endpoints, self-link и poison marker; generic getters по ID не принимают principal/project scope. DB схема не закрепляет совместный scope endpoints composite FK. |
| S11 — evidence graph Rust | MODIFY | Просмотренные create/get helpers помечены #[cfg(test)]; они не доказывают production evidence writer. |
| S12 — memory access policy | ACCEPT / MODIFY integration | Сам admission predicate содержит principal/workspace/project/namespace, state, scope/visibility/sensitivity и grant checks; он не устраняет post-check revocation race в отдельных call sites. |
| S16 — SQL schema/evidence | MODIFY | Есть append-only и revision-currentness элементы, но есть mutable GUC bypass; item/card edge endpoint tenant binding не везде закреплён composite FK; relation edge не имеет trust_state. |

## 4. P1 — обязательные исправления до security acceptance

### P1-01. Нет линейной повторной авторизации на границе финальной выдачи

**Source facts.**
- S01 5320–5450 получает principal из configured memory principal, выполняет Qdrant candidate search, затем вызывает memory_card_read_allowed для principal/project/namespace/card ID, отдельно загружает карточку через get_memory_card, проверяет project/namespace/status/truth_state и после этого собирает результат и возвращает tool_result.
- S12 280–380 и 940–1015 определяет PostgreSQL read-admission predicate с active caller, workspace, точным project/namespace, scope_allowed, visibility/sensitivity и роль/team-aware grant ветвью.
- S02 365–525 и 540–720 выполняет scoped lexical/temporal retrieval, затем touches, собирает payload, помещая principal_code в security_context.
- В просмотренных вызовах нет общей транзакции, блокировки authorization version или повторной проверки после hydration непосредственно перед tool_result/final dispatch.

**Attack schedule.**
1. T1 проходит memory_card_read_allowed при действующем grant.
2. T1 получает тело card через отдельный get_memory_card и начинает собирать ответ/context pack.
3. T2 отзывает grant, переводит card в inactive/superseded либо отзывает текущую principal membership.
4. T1 отправляет уже загруженное содержимое без final currentness/ACL check.
5. Результат раскрывает данные, которые уже недоступны на момент выдачи.

Это потенциальная TOCTOU-disclosure race. Источники доказывают раздельные шаги и отсутствие видимой финальной проверки в разрешённых диапазонах; возможность конкретной interleaving зависит от транзакционного контекста/dispatch path, который в этом H1 scope не проверялся.

**Correction.**
- Ввести единый final authorization gate после hydration и до сериализации/dispatch: principal, workspace/project/namespace, purpose/recipient, exact card version/currentness и grant revision проверяются одной согласованной операцией.
- Зафиксировать revocation/currentness linearization point. H2 должен отдельно определить допустимую транзакционную/lock protocol; H1 не выносит H2 resource/transaction verdict.
- Не считать security_context.principal_code в готовом JSON доказательством повторной авторизации.

### P1-02. Cache/single-flight reuse: повторная авторизация не доказана

**Source facts.**
- S04 420–450 распознаёт same-thread cache replay по состоянию cache_reuse_reference.state = same_thread_context_pack_replay и начинает model_visible_same_thread_cache_reuse_payload.
- S02 540–720 формирует контекстный payload и включает security_context.principal_code.
- В разрешённых диапазонах не показано сравнение текущего principal/recipient/purpose/authorization epoch с владельцем исходного context pack перед replay; не показано и отдельное повторное разрешение для каждого single-flight waiter.

**Threat / uncertainty.**
Кэш может содержать bytes и graph topology, полученные при ранее действовавшем grant. Same-thread является границей беседы, но само по себе не доказывает неизменность principal, project membership, team/role grant, sensitivity или recipient. При revoke/role change повторная выдача старого payload может обойти новую ACL state.

Это **не доказательство**, что полный cache implementation лишён проверки: разрешённые диапазоны не содержат полного cache lookup/key/invalidation/single-flight flow. Поэтому H1 не принимает cache reauthorization как доказанную гарантию.

**Correction.**
Cache key/reuse eligibility должны включать canonical principal identity, workspace/project/namespace, purpose, recipient, authorization/grant revision и resource/currentness revision. На cache hit и на single-flight completion каждый waiter выполняет собственную reauthorization. Reuse запрещается при изменении любой из этих величин. Нужен отдельный scoped review точных cache lookup, single-flight owner/waiter и final dispatch ranges.

### P1-03. Card-to-card relation read может вернуть active edge с poisoned evidence

**Source facts.**
- S08 3710–3830 создаёт authorized_cards через MEMORY_CARD_READ_ADMISSION_PREDICATE и соединяет обе стороны edge: authorized_source и authorized_target. Это положительная защита обоих endpoints.
- Тот же SELECT фильтрует project_id, namespace_id, включение хотя бы одного заданного card ID и временную валидность valid_from/valid_to, но в прочитанном SQL не фильтрует relation_state и poison marker.
- S09 1–408 проверяет poisoned и safety.poisoned при create_memory_relation_edge; relation_state по умолчанию active.
- S16 1640–1680 задаёт relation_state = active/inactive/superseded/archived, но не задаёт trust_state и не содержит DB CHECK для poisoned evidence marker.
- S05 160–215 и S04 190–290/420–450 сериализуют relation_state и evidence; отдельное поле trust_state для card relation edge отсутствует.

**Attack schedule.**
1. Старый/imported/direct-writer row имеет relation_state=active и evidence_span с poison marker либо с недоверенной/неполной lineage.
2. Read query authorizes both cards, но не исключает relation по poisoned/evidence status.
3. Serializer сохраняет relation_state=active и evidence.
4. Consumer получает формально active relation вместе с poisoned evidence и может использовать его как положительную связь.

Writer-side check снижает риск только для вызовов через create_memory_relation_edge. Он не заменяет read-time fail-closed validation и не доказывает безопасность старых строк/других writers.

**Correction.**
- Разделить relation lifecycle и trust: relation_state не должен быть заменой trust_state.
- Для current positive context включать только отношения, которые имеют допустимый lifecycle state, актуальный time interval и independently verified trust/evidence lineage.
- Повторно валидировать poison/quarantine/stale evidence на read, а не только на write.
- Не превращать inactive/superseded/archived relationships в положительные связи; исторические связи выводить отдельно с явной исторической маркировкой.

### P1-04. Access-touch не является доказанным MemoryUseReceipt

**Source facts.**
- S08 1350–1400 содержит touch_memory_cards_access и touch_memory_items_access. Обе функции обновляют счётчики/strength/utility по массиву UUID.
- S01 5320–5450 и S02 365–525 вызывают эти updates после получения результатов; ошибки touch не должны ломать retrieval и игнорируются/логируются.
- Touch API не принимает principal, consumer, recipient, purpose, request ID/idempotency key, exact item/card revision, outcome или dispatch acknowledgment.
- Повторный вызов для того же UUID повторно увеличивает access_count/strength/utility; в просмотренном контракте нет защиты от replay.

**Conclusion.**
Эти операции являются статистическим touch, а не доверенным свидетельством того, что конкретный principal действительно получил/использовал точную версию памяти. В просмотренных диапазонах H1 не обнаружил полноценного MemoryUseReceipt producer/consumer contract. Нельзя использовать touch counters как доказательство фактического использования или как основание для trust/retention decisions без отдельного authenticated receipt.

**Correction.**
Ввести immutable receipt с canonical authenticated producer и consumer, principal/recipient, purpose, action, outcome, exact memory_item/card ID + version/revision, authorization epoch, timestamp и idempotency key. Receipt создаётся в согласованной точке успешного final dispatch/acknowledged use; повторные события с тем же idempotency key не меняют счётчик. Access metrics должны выводиться из receipts либо иметь отдельную явно недоверенную семантику.

### P1-05. Mutable custom GUC обходит evidence revision guard

**Source facts.**
- S16 2980–3235 определяет guard_evidence_node_reference.
- Перед lock_evidence_entity и повторным evidence_entity_revision guard проверяет current_setting('amai.bulk_evidence_backfill', true) = 'on'; при таком значении сразу выполняется RETURN NEW.
- То есть включённое значение обходит runtime revision lock/check.
- Комментарий связывает bypass с bootstrap backfill, который держит schema locks и использует ту же locked snapshot.
- PostgreSQL принимает настройки для двухчастных custom option names как placeholders. Имя amai.bulk_evidence_backfill соответствует этой форме. См. официальную документацию PostgreSQL: https://www.postgresql.org/docs/current/runtime-config-custom.html.

**Threat.**
Если writer-role, способная вставлять evidence_nodes, может устанавливать это custom option, bypass-флаг не является секретным migration capability. Один лишь current_setting не доказывает, что запрос выполняется из доверенного bootstrap transaction и под нужным DB role. Тогда можно вставить evidence node с устаревшей entity_revision без штатного lock/recompute guard.

**Correction.**
- Не использовать свободно устанавливаемый session GUC как единственный security gate.
- Ограничить backfill отдельной миграционной DB identity/role и проверять session_user/current_user в защищённом пути.
- Предпочесть owner-controlled SECURITY DEFINER procedure или иной механизм, который не может быть включён обычной application role.
- Добавить отрицательный контроль: application role пытается установить флаг и вставить revision mismatch — операция обязана fail closed.
- Сохранить исходное условие bootstrap: bulk bypass допустим только внутри доверенной миграционной транзакции с доказанной блокировкой canonical source tables.

## 5. P2 — архитектурные и доказательные пробелы

### P2-01. Principal в direct recall — process-configured, а не явно request-bound

В S01 5320–5450 principal берётся из configured_memory_principal_code() до обработки запроса. В этом handler не видно получения canonical caller identity из текущего MCP request/session. Это безопасно только при deployment model «один изолированный MCP service principal на доверенный client/security domain». Если один процесс обслуживает несколько агентов/пользователей/получателей, все запросы могут получить один principal context.

**Нужно подтвердить у владельца:** один ли процесс строго привязан к одному principal и security domain; если нет — principal должен приходить из аутентифицированного request context, а не общего process config.

### P2-02. Generic item-edge helpers не реализуют principal-bound API boundary

S10 1–550 и 549–774 показывает, что create_memory_edge валидирует наличие и project/namespace scope обоих item endpoints. Однако функция не принимает principal. get_memory_edge и get_memory_conflict ищут запись по UUID без caller/project/namespace admission. В S09 get_memory_relation_edge аналогично загружает edge по ID без principal argument.

Это не доказывает внешний exploit: call sites и upstream admission в данный H1 allowlist не входят. Но эти функции нельзя считать самостоятельной security boundary. Требуется либо сделать их строго internal после обязательного scoped authorization, либо передавать principal/scope и применять admission внутри самого read/write API.

### P2-03. Endpoint tenant consistency не закреплена composite foreign keys

S16 1640–1680 и 2170–2255 показывает individual FK на source/target card/item IDs и отдельные project/namespace/workspace columns. В просмотренных DDL нет composite FK, который сам по себе гарантирует, что оба endpoint принадлежат именно указанным workspace/project/namespace. Rust write paths S09/S10 проверяют это до insert, а relation-edge list read path S08 повторно авторизует обе стороны; это снижает риск для этих конкретных путей, но целостность хранения зависит от соблюдения одного и того же writer path.

Рекомендуется закрепить tenant consistency на уровне БД composite unique/FK для source и target endpoints. Конкретный способ должен быть согласован с H2 resource/transaction ownership; H1 не делает H2 verdict.

### P2-04. Card relation state и item-edge trust имеют разные модели

S16 1640–1680 и S09 показывают, что memory_relation_edges имеют relation_state, но не отдельный trust_state. S16 2170–2255 и S10 показывают для memory_edges самостоятельные edge_state, trust_state и validity_basis. Следовательно, active в card relation нельзя интерпретировать как verified trust. Нужны независимые поля/инварианты для lifecycle и trust, явная политика переходов и consumer rule, запрещающий позитивную активацию только по relation_state.

### P2-05. Production evidence writer не доказан просмотренными Rust ranges

Функции validate_evidence_envelope, create_evidence_node, get_evidence_node и create_task_evidence_edge в S11 230–560 помечены #[cfg(test)]. Это тестовые helper paths, а не доказательство production producer/consumer authorization. В S16 2980–3235 видны таблицы evidence_nodes/task_evidence_edges, composite scope FKs, append-only trigger, entity revision guard и evidence_nodes_currentness view. Однако тело guard_task_evidence_edge_currentness начинается за пределом разрешённого диапазона и не читалось.

Итог: SQL содержит полезные evidence-currentness primitives, но production writer, его authenticated producer identity и фактическое использование этих constraints в runtime не подтверждены этим scope.

## 6. Положительные элементы, которые следует сохранить

1. **Qdrant — candidate-only.** S06 1–280 возвращает card IDs/scores после project/namespace payload filter. S01 затем выполняет PostgreSQL read admission, точную загрузку и проверки project/namespace/status/truth_state. Векторный payload не должен становиться authority.
2. **Оба card endpoints проверяются на read.** S08 3710–3830 строит authorized_cards из общего memory-card admission predicate и отдельно join-ит source и target. Это правильная основа tenant isolation для relation neighborhood.
3. **Централизованный memory-card admission.** S12 280–380 и 940–1015 связывает caller с active agent/workspace, точным project/namespace, provenance scope, visibility/sensitivity и policy grant ветвью.
4. **Evidence revision/currentness primitives.** S16 2980–3235 содержит entity revision calculation, lock, append-only node и currentness view. Их стоит сохранить, но закрыть GUC bypass и доказать production writer.
5. **Explicit lifecycle labels.** Serializer сохраняет relation_state, а item edges имеют отдельные state/trust fields. Это полезно, пока consumer не смешивает lifecycle и trust.

## 7. Source-grounded attack / race schedules

| ID | Последовательность | Риск | Что должно остановить |
|---|---|---|---|
| A1 | Qdrant candidate → PostgreSQL allow → отдельный hydrate → ACL revoke/card retirement → final dispatch | Раскрытие уже отозванной карточки | Final reauthorization/authorization epoch на границе dispatch |
| A2 | Ранее сформированный context pack → same-thread cache replay после grant/role/recipient change | Повторная выдача bytes/topology старого security context | Principal/purpose/recipient/grant-version-bound cache key и повторная проверка каждого waiter |
| A3 | Relation row с active state и poison/invalid evidence появляется через legacy/import/direct write → edge list read → serializer | Poisoned relation возвращается с active lifecycle marker | Read-time trust/poison filter плюс DB invariant |
| A4 | Touch для одного UUID повторяется или вызывается без реального successful dispatch | Подмена evidence of use, искусственное усиление метрики | Authenticated immutable MemoryUseReceipt с exact version и idempotency |
| A5 | Writer с INSERT privilege устанавливает amai.bulk_evidence_backfill=on → вставляет stale entity_revision | Обход evidence currentness guard | Role-bound migration capability; application role не может включить bypass |

## 8. Рекомендованный план исправления

**P1 gates (обязательны до security acceptance):**
1. Сформировать единый principal/purpose/recipient-bound authorization snapshot и final dispatch gate для direct recall/context pack; синхронизировать его с revocation/currentness.
2. Доказать и закрепить cache/single-flight reauthorization для каждого principal и каждого waiter; invalidation по authorization/resource revision.
3. Ввести read-time relation trust/poison validation и разделить relation lifecycle от trust state.
4. Заменить трактовку touch counters как использования на authenticated, version-bound, idempotent MemoryUseReceipt.
5. Закрыть evidence backfill bypass через доверенную DB role/procedure, а не только custom GUC.

**P2 hardening:**
6. Подтвердить single-principal process isolation или сделать caller principal request-bound.
7. Ограничить generic edge getters/writers проверкой principal и точного tenant scope.
8. Добавить composite endpoint scope constraints в PostgreSQL.
9. Доказать production evidence writer и реальный путь вызова currentness guard; отдельно проверить trigger body, выходящий за пределы данного R4 allowlist.

## 9. Ограниченные cross-role вопросы

- **H2:** определить допустимый transaction/lock protocol для ACL revoke/currentness и final dispatch; оценить последствия composite endpoint constraints для resource/transaction ownership. Это handoff-вопрос, не H1/H2 verdict.
- **H3:** при отдельном назначении формализовать relation lifecycle × trust-state × temporal validity × evidence freshness transition relation. H1 не выносит formal/oracle adjudication.
- **H0:** подтвердить deployment principal model (изолированный процесс на principal или multi-caller service), назначить owner для receipt contract и определить, требуется ли отдельный cache/single-flight/evidence-writer source scope.

## 10. Ограничения проверки

- Это source-only H1 security/privacy review по immutable R4 ranges.
- Не читались S07, другие файлы/строки, H2/H3 reports, TaskCtl/AWC internals, DB rows/catalogs, Qdrant/NATS, runtime/network/host, tests, build, benchmarks, VM или deployment.
- Никакие product source files не изменялись; тесты и proof не запускались.
- Никаких утверждений о runtime exploitability, фактической конфигурации DB roles, внешней доступности generic helpers или производственном cache path без разрешённых доказательств не делается.
- No H0 acceptance claim; no normative adoption; no implementation/security signoff.

## 11. Внешняя техническая справка

PostgreSQL documentation, Customized Options: https://www.postgresql.org/docs/current/runtime-config-custom.html — описывает приём настроек для любых двухчастных custom parameter names как placeholders. Это подтверждает, что custom option name нельзя считать само по себе защищённым capability; право использования backfill bypass должно устанавливаться отдельной role/privilege boundary.

---

**H1 disposition: MODIFY.** Продвижение дизайна возможно после закрытия P1 и доказательного подтверждения P2; до этого security acceptance не выносится.
