# H1 — проверка безопасности Memory Core / WMA по R3

Дата: 2026-12-03  
Задача: `AMAI-20261203-2481c0cc`  
Роль: постоянная H1 — безопасность, приватность и assurance  
Результат: **ограниченный source-only review; не является реализацией, runtime-аудитом, формальным security sign-off или разрешением Gate 3.**

## 1. Итог для архитектора

Проверка обнаружила два прямых дефекта поведения на уровне просмотренных фрагментов и несколько областей, в которых безопасность нельзя подтвердить без дополнительных разрешённых материалов.

1. **Retrieval-touch изменяет долговременные показатели памяти.** В просмотренных функциях извлечение увеличивает счётчики доступа и меняет `strength` у карточек / `utility_score` у memory items. Сам факт появления записи в выдаче не доказывает её полезность, фактическое раскрытие адресату или успешное применение. Это создаёт потенциальный цикл самоподкрепления для некачественных или отравленных записей. Предварительная оценка: **P2**; фактическое влияние этих показателей на конечное WMA-ранжирование не проверялось, поскольку S07 исключён из scope.

2. **Неактивные relation edges могут учитываться как достаточное структурированное окружение.** SQL-выборка проверяет доступность обеих endpoint-карточек, scope и временную валидность, но не исключает `inactive`, `superseded` или `archived` по `relation_state`. Router считает любое положительное `relation_edge_count` достаточным, когда summary недостаточно. Поле состояния сериализуется, поэтому нельзя утверждать, что edge ошибочно помечается активным; проблема находится в условии достаточности. Предварительная оценка: **P2**.

3. **Финальная авторизация при раскрытии данных, cache reuse и dispatch не доказана.** Просмотренные участки показывают сбор context pack, security-context/provenance и PostgreSQL admission в отдельных точках, но разрешённые диапазоны не включают полный cache/single-flight lifecycle и финальный sender/dispatch. Возможность отзыва ACL между первоначальной проверкой и раскрытием — обоснованная race-гипотеза, но не подтверждённая уязвимость. Статус: **OWNER-UNKNOWN; условный риск P2 до отдельной проверки**.

Положительный результат: в видимой semantic-recall цепочке Qdrant используется для выдачи кандидатов (ID/score), а фактическое содержимое загружается из PostgreSQL после проверок principal/project/namespace и повторной проверки состояния карточки. Это снижает риск доверия к vector payload как к авторитетному содержимому. Доказательство ограничено просмотренным фрагментом; общая изоляция Qdrant, конфигурация alias/collection, backup и deployment topology не входят в scope.

**Ни P0, ни подтверждённого P1 в разрешённых диапазонах не установлено.** Это не означает отсутствия таких рисков в непроверенных слоях. Все оценки P0–P3 предварительные и ограничены заявленной поверхностью.

## 2. Scope и custody

### 2.1 Контрольный документ и checkout

- Scope authority: `notes/GRAPH_CORE_MEMORY_WMA_H1_ONLY_SOURCE_AUDIT_SCOPE_R3_20261203.md`
- SHA-256 R3: `8c1fe8a004f58f07d0155917b4be1a84568969c73ff31be4f64e73bded3581ec`
- R3: 99 строк / 10 485 байт; regular file; mode `0600`; dev `66306`; inode `112460860`.
- Product root: `/home/art/agent-memory-index`
- Branch: `main`
- Expected and observed HEAD: `50ef0d7cb012921f4440a651682d08869f03c1b1`

TaskCtl #2481 и H0-подтверждённый R3 задают один и тот же единственный выход:  
`architecture-renewal/h1/298_H1_MEMORY_WMA_CURRENT_SOURCE_SECURITY_REVALIDATION_R3_20261203.md`

Исторические #509 и #fef74da1 не возобновлялись. R2, #295 и выходы других ролей не использовались.

### 2.2 PRE / POST и leases

- Сначала получен полный набор из 14 leases одной операцией: 13 READ + единственный WRITE для #298.
- До PRE и чтения содержимого не выполнялось частичного захвата.
- R3 прочитан в пределах 1–99; отдельный sentinel offset=100/limit=1 вернул пустой EOF.
- Список TaskCtl bootstrap pins сверялся с R3 после получения полного набора; расхождений не обнаружено.
- Первоначальный POST после разрешённых чтений совпал с PRE для всех 13 READ inputs; выход #298 оставался отсутствующим.
- После истечения первого TTL повторно захвачен тот же полный набор 14 leases одной операцией в той же H1 TaskCtl-сессии. Независимый `locks.sh` подтвердил все 14 активных записей с владельцем H1 / account `93484fb647a86136a5c9c93a0822f050` / agent `role_08713e66dda475548a0fc2ab4677c9a16ed43706` / session-audit `c27f1505-7902-43a0-bd47-30c8bf0b58e1`.
- Свежий POST после повторного захвата подтвердил для всех 13 inputs соответствие SHA-256, line count, byte size, file type, mode, dev, inode и nlink закреплённым значениям. Для R3 также подтверждены 99 строк, 10 485 байт и точный SHA-256. Product root, branch и HEAD не изменились.
- Выход #298 на свежем POST отсутствовал.
- AWC checkpoint обновлён до revision **114** после свежего POST; задача остаётся active/processing, `stateConflict=false`.

В свежей команде fingerprint census первая проверка S05 содержала опечатку в абсолютном пути; ошибочный путь не был найден и не засчитывался. S05 был отдельно проверен по точному пути `/home/art/agent-memory-index/src/retrieval/retrieval_support_render.inc`; SHA-256, строки, размер и файловые идентификаторы совпали с pin. Никакого содержимого через ошибочный путь не читалось.

### 2.3 Закреплённые pins и фактически просмотренные интервалы

| Pin | Файл | SHA-256 | Lines / bytes | Mode; dev; inode | Фактически прочитанный диапазон |
|---|---|---|---:|---|---|
| R3 | `notes/GRAPH_CORE_MEMORY_WMA_H1_ONLY_SOURCE_AUDIT_SCOPE_R3_20261203.md` | `8c1fe8a004f58f07d0155917b4be1a84568969c73ff31be4f64e73bded3581ec` | 99 / 10485 | 0600; 66306; 112460860 | 1–99; пустой EOF sentinel 100 |
| S01 | `src/mcp.rs` | `2575731a1413f58d47a3206457f704ab4a056fe7c8ec46efb9c68427e2162b14` | 13679 / 538103 | 0600; 66306; 110369549 | 5320–5450 |
| S02 | `src/retrieval/retrieval_context_pack_prepare_scope.inc` | `6655184947c275ca23c2177e7ea2f1002ea9873fe7a902dd3808f89c0c173cc0` | 759 / 32035 | 0664; 66306; 110369118 | 365–525; 540–720 |
| S03 | `src/retrieval/retrieval_router_scope.inc` | `06beb53ebf65085e2ef3bbdabe026ebdb832775ad7c4464ebe775d31c1badcbc` | 280 / 8445 | 0664; 66306; 110369148 | 202–280; пустой EOF sentinel 281 |
| S04 | `src/retrieval/retrieval_context_pack_payload.inc` | `430d43b31a547310f7ed29c98ffea93cd890e9cecb664b7c74e0cc438c1342eb` | 683 / 26507 | 0664; 66306; 110369039 | 190–290; 420–450 |
| S05 | `src/retrieval/retrieval_support_render.inc` | `81b45df789eab448605f963cbea03f621ac3449a3487ea14338247d6c9c8a6f9` | 252 / 8752 | 0664; 66306; 110369133 | 160–215 |
| S06 | `src/memory_vectors.rs` | `5c594ad117d7303520d9949c6436bef38b31a3134147f1e36b719336045c77d5` | 300 / 11920 | 0600; 66306; 110369198 | 1–280 |
| S08 | `src/postgres/postgres_memory_runtime.rs` | `d4fd72638205366a9e32f29578e21cefa28404a6901d2fd528acf4b48675bb64` | 3947 / 143569 | 0664; 66306; 110369622 | 1350–1400; 3710–3830 |
| S09 | `src/postgres/postgres_memory_relation_edges.rs` | `5c7486ab628308522812f35798ff5c1c05efa1bbdba1eefadc8ad6ffa43ed734` | 408 / 14221 | 0664; 66306; 110368992 | 1–408; пустой EOF sentinel 409 |
| S10 | `src/postgres/postgres_memory_edges_conflicts.rs` | `345564c55748c91cc465be93a8041c9f8578907f3d5ae7a2877d11aad6da13ec` | 774 / 27863 | 0664; 66306; 110377004 | 1–550; 549–774; пустой EOF sentinel 775 |
| S11 | `src/postgres/postgres_evidence_graph.rs` | `9909e43b9d9888518e039eb910734c67ca3ef6c5371eabb5d67a2b1e3a823458` | 1249 / 44476 | 0664; 66306; 110371291 | 230–560; 760–810 |
| S12 | `src/postgres/postgres_memory_access.rs` | `4b7d544582cb94a4bb0eb55af1ab98cf87b23bbeedd12799f399092f0df55e32` | 1465 / 65895 | 0664; 66306; 110369156 | 280–380; 940–1015 |
| S16 | `sql/000_bootstrap.sql` | `c9071808b68fdc4e16b2fb7c698340514c1428dec49b2420a3870fe1368d8a28` | 6932 / 277362 | 0664; 66306; 109840082 | 1640–1680; 2170–2255; 2980–3235 |

S07 (`memory_ranking.rs`) был явно исключён и не читался. Другие product paths/ranges, R2, отчёты других ролей, tool source, DB/catalogs, Qdrant runtime, config, tests и generated files не читались.

## 3. Метод и границы доказательства

- Это статический анализ только закреплённых фрагментов; никакие тесты, сборки, benchmarks, DB/SQL runtime, Qdrant runtime или сервисные сценарии не запускались.
- Факт означает непосредственно видимое поведение разрешённого исходного фрагмента или DDL. Инференция означает логическое следствие видимых фрагментов, которое зависит от непроверенных вызовов/слоёв. Предложение — рекомендуемый дизайн, не существующая реализация. OWNER-UNKNOWN — вопрос, который нельзя разрешить в данном scope.
- Не просматривались S07, полные определения отдельных predicates, все публичные call sites, cache/single-flight implementation и финальная отправка контекста. Не предполагается, что непроверенный consumer не выполняет дополнительную фильтрацию.
- Никаких изменений product files, БД, конфигурации, зависимостей или runtime не производилось.

## 4. Результаты по источникам: ACCEPT / MODIFY / REJECT

### R3 — ACCEPT как управляющий scope

H0-подтверждённый R3 является единственным источником разрешённых диапазонов и output path. Его digest, параметры и разрешённые границы совпали с TaskCtl bootstrap pins. Смысл ACCEPT здесь — принятие scope-контроля, а не техническая сертификация реализации.

### S01 — `src/mcp.rs` — MODIFY / условный ACCEPT для видимой admission-цепочки

В просмотренном semantic recall пути:
- lexical PostgreSQL поиск выполняется в пределах project/namespace и principal;
- semantic candidates используются как идентификаторы/score;
- для candidate выполняется `memory_card_read_allowed` с principal/project/namespace/card ID;
- фактическая карточка загружается из PostgreSQL;
- после загрузки видны повторные проверки project/namespace, active status и current truth state.

Это поддерживает вывод, что Qdrant payload не является авторитетным телом карточки и сам по себе не предоставляет право чтения.

Ограничение: проверка admission и получение строки — отдельные операции; в разрешённом диапазоне не доказаны единый snapshot и повторная проверка текущего ACL непосредственно перед сериализацией/dispatch. В этой части вывод не расширяется за пределы видимого фрагмента.

Рекомендация: привязать final disclosure authorization к точным object ID + revision + recipient + purpose и версии политики; при смене policy epoch повторно авторизовать или отказать.

### S02 — `retrieval_context_pack_prepare_scope.inc` — MODIFY

Видны подготовка context pack и вызовы access-touch при retrieval, включая обработку raw evidence; ошибки touch не являются условием отказа от retrieval. Видны связанные с контекстом данные principal/security scope и provenance.

Риск: retrieval создаёт устойчивые side effects в статистике и scoring-полях без отдельного подтверждения использования. Полная реализация cache/single-flight и финальная проверка получателя за разрешёнными диапазонами не установлены.

Рекомендация: разделить retrieval telemetry и доверенный use accounting; обязать cache reuse пройти тот же admission и disclosure gate, что и свежая выдача.

### S03 — `retrieval_router_scope.inc` — MODIFY

Если summary недостаточен, положительный `relation_edge_count` сам по себе приводит к `structured_graph_neighborhood_sufficient`. Видимое условие не различает активные и исторические relation edges.

Риск: неактивная связь может создать ложное положительное основание считать структурированное окружение достаточным. Нельзя утверждать, что последующие consumer-слои точно не отфильтровывают такие связи: они не входят в scope.

Рекомендация: считать достаточность по отдельному active/verified subset; исторические связи оставлять доступными как явно обозначенный контекст, но не использовать как положительное основание достаточности/доверия.

### S04 — `retrieval_context_pack_payload.inc` — MODIFY / OWNER-UNKNOWN по cache dispatch

Видны построение payload и идентификаторы контекстного пакета/security context. Компактная сериализация raw evidence может включать само содержимое, а не только метаданные; provenance/truth/trust/verification и временные поля сохраняются в ряде структур. Это чувствительный путь раскрытия, а не безопасная метаинформация по умолчанию.

Не доказаны полный cache reuse lifecycle, single-flight key isolation, реальная привязка кеша к recipient/purpose/policy epoch и финальная повторная авторизация перед dispatch.

Рекомендация: хранить в cache security binding (principal/tenant/project/namespace, purpose, recipient, policy epoch, object revisions) и fail closed при любом несовпадении; кешированный payload не должен обходить admission или disclosure PEP.

### S05 — `retrieval_support_render.inc` — ACCEPT в наблюдаемой сериализации; ограничение

Сериализация relation edge включает `relation_state`, evidence/source/event references и временные поля. Поэтому по этому фрагменту нельзя утверждать, что исторические edge намеренно выдаются как active. При этом presence самого state в JSON не устраняет проблему router sufficiency: верхний слой уже может использовать count без фильтрации state.

Ограничение: call site, авторизация на конкретного получателя и момент отправки не проверены.

### S06 — `memory_vectors.rs` — MODIFY / частично положительный контроль

Положительный контроль: `search_cards` разрешает настроенный alias/collection, применяет project/namespace filters и возвращает ID/score, а не текст карточки. Вместе с S01 это согласуется с candidate-only ролью vector store в просмотренной цепочке.

Риски и неизвестное:
- embeddings строятся из title/body/summary, поэтому vector representation сама является чувствительным производным содержимым;
- глобальный alias/collection и фактическая tenant separation, backup, retention и delete propagation не устанавливаются по разрешённому фрагменту;
- `drop_inactive_card_points` удаляет Qdrant points по списку неактивных карточек, затем очищает PostgreSQL point references без видимого повторного условия current state. При конкурентной реактивации возможны удаление vector и потеря ссылки на него для уже активной карточки. Это прежде всего индексная целостность/доступность; видимый lexical PostgreSQL fallback снижает вероятность полной потери retrieval.

Рекомендация: при delete/deactivate/reactivate использовать compare-and-swap по revision/state или транзакционный outbox с идемпотентной сверкой состояния; проверять current state перед clearing point reference. Для vector payload/embed/backups определить и подтвердить отдельный tenant/security boundary.

### S08 — `postgres_memory_runtime.rs` — MODIFY

В видимых touch-функциях `touch_memory_cards_access` увеличивает access counters/last-access и сдвигает `strength` к 1; аналогично touch memory items повышает access counters и `utility_score`. Вызовы находятся на retrieval preparation пути. Это подтверждает durable reinforcement от retrieval, но не подтверждает, что поля являются trust score или что они непосредственно меняют конечное WMA ranking: S07 не просмотрен.

В `list_memory_relation_edges_for_cards` видны проверка admission для source и target карточек, фильтры project/namespace и временной валидности, но не фильтр `relation_state='active'`. Состояние возвращается вызывающему слою.

Рекомендация: раздельные счётчики retrieval/disclosure/consumption/outcome; active-only relation count для положительной достаточности; явное историческое представление остальных состояний.

### S09 — `postgres_memory_relation_edges.rs` — MODIFY / OWNER-UNKNOWN по внешней достижимости

Видимый helper создания relation edge:
- проверяет проект/namespace обеих карточек;
- запрещает self-link;
- требует evidence и отклоняет poison-состояния;
- принимает relation state с default active; DB CHECK ограничивает допустимые состояния.

Helper чтения edge по ID не принимает principal в видимой сигнатуре. Это не доказывает публичный обход ACL: внешний call site и envelope authorization не входят в просмотренные диапазоны.

Рекомендация: доказать authZ на всех публичных call sites; добавить DB-level cross-scope invariant для endpoints, чтобы сохранение одинакового project/namespace source/target не зависело только от одного application helper.

### S10 — `postgres_memory_edges_conflicts.rs` — ACCEPT для разделения модели; MODIFY для caller admission

Item-to-item memory edges используют отдельные `edge_state`, `trust_state`, `validity_basis`; conflict records имеют отдельные состояния. Создание видимо проверяет точный project/namespace endpoint scope, self-link, evidence и poison/missing evidence. Это правильное семантическое отделение item edge от card-to-card relation edge.

Чтение edge/conflict по ID не показывает principal-параметр в видимой сигнатуре. Достижимость этих helpers из публичного API и authZ до вызова здесь не установлена.

Рекомендация: сохранять независимые state/trust dimensions; проверить политику каждого публичного reader, а не считать ID lookup эквивалентом разрешения на чтение.

### S11 — `postgres_evidence_graph.rs` — ACCEPT для видимых SQL-инвариантов; ограничение runtime claims

Часть видимых helper-функций помечена `#[cfg(test)]`; они не засчитываются как production runtime enforcement.

В SQL-схеме видны scope/revision-aware evidence node identity, проверка current entity revision, запрет обычных UPDATE/DELETE и freshness view. Для task/evidence edges видны composite foreign keys, связывающие workspace/project/namespace, а также ограничения state/trust/freshness. Это полезные инварианты хранения.

Исключение для bulk backfill зависит от `current_setting('amai.bulk_evidence_backfill')='on'`. Кто может установить этот параметр, в каком transaction scope и с какими lock guarantees — OWNER-UNKNOWN. Не утверждается наличие эксплуатации.

### S12 — `postgres_memory_access.rs` — ACCEPT только в видимой части; полный policy — OWNER-UNKNOWN

В видимых начале/конце общего admission predicate и в вызывающем коде прослеживаются проверки активного агента, workspace/project/namespace и provenance visibility/sensitivity/owner/team/role access. `memory_card_read_allowed` использует общую predicate.

Большая середина predicate (строки 381–939) запрещена scope и не читалась. Поэтому невозможно дать вердикт о полном наборе условий, порядке short-circuit, fail-open/fail-closed и всех исключениях. Нельзя приписывать непроверенным условиям конкретную семантику.

Рекомендация: отдельный полный аудит predicate в новом явно ограниченном scope и тестовая матрица allow/deny по principal, namespace, sensitivity, provenance и lifecycle.

### S16 — `sql/000_bootstrap.sql` — MODIFY / ACCEPT для отдельных ограничений

Видимые DDL constraints фиксируют допустимые состояния relation edges и отдельные trust/state поля item-to-item edges. Evidence graph имеет более строгие scope-bound composite FKs и append-only/currentness guards.

Для `memory_relation_edges` source/target имеют отдельные FK к карточкам, однако в просмотренной DDL нет composite FK, который бы дополнительно гарантировал равенство workspace/project/namespace у обеих endpoint-карточек полям самой edge. Helper S09 выполняет application-level проверки, но прямой SQL writer/другая write path теоретически может обойти такой инвариант. Прямой путь обхода из публичной поверхности не доказан.

Рекомендация: после отдельной проверки всех существующих данных и ключей добавить составной FK либо эквивалентный trigger constraint; проверить, что все writers удовлетворяют ему до миграции.

## 5. Сценарии угроз и гонок

### 5.1 Самоподкрепление retrieval-touch — P2

1. В памяти находится неточная/отравленная запись.
2. Запись неоднократно попадает в результаты поиска — в том числе из-за поискового запроса, созданного тем же агентом/автоматизацией.
3. Retrieval-touch повышает `access_count`, `strength` или `utility_score`.
4. Если эти поля используются дальнейшим ranking/retention, запись получает дополнительное преимущество без подтверждённого использования.

Факт шагов 2–3 виден в разрешённых фрагментах. Влияние на окончательный ranking и возможность внешнего инициирования шагов 1–2 здесь не проверялись (S07 и ingestion path вне scope). Рекомендация — не повышать доверие/utility на одном событии Retrieve.

### 5.2 Неактивная relation edge как сигнал достаточности — P2

1. Две endpoint-карточки доступны и проходят project/namespace admission.
2. Edge имеет допустимое историческое состояние, например `inactive`, `superseded` или `archived`, но остаётся временно допустимым.
3. Edge попадает в выборку, потому что query не фильтрует relation_state.
4. Router видит `relation_edge_count > 0` и может объявить structured neighborhood sufficient.

Шаги 2–4 следуют из просмотренных условий. Сериализация сохраняет `relation_state`; дальнейшая фильтрация неизвестна. Рекомендация — separate active count and historical count.

### 5.3 Отзыв ACL между admission и раскрытием — условный P2 / OWNER-UNKNOWN

1. Запрос проходит первоначальную ACL admission.
2. Карточка или raw evidence загружается и включается в context pack/cache.
3. Между admission и сериализацией/внешней отправкой право отзывается или меняется policy epoch.
4. Если final sender использует устаревший authorization result или cache bytes без повторной проверки, данные могут быть раскрыты после отзыва.

Это race schedule, а не установленный exploit: cache/single-flight и sender path не входят в R3 ranges. Требуется отдельное доказательство final PEP, policy/version binding и атомарного порядка revoke/disclose.

### 5.4 Реактивация карточки во время удаления vector point — P2 (индексная целостность)

1. Очистка выбирает карточку как inactive.
2. Удаляет Qdrant point.
3. Карточка конкурентно реактивируется.
4. Очистка очищает PostgreSQL point reference без видимого current-state guard.

Возможный результат — active card без корректной vector reference/point. Видимый lexical fallback снижает влияние на доступность, но не устраняет индексную рассогласованность.

### 5.5 Cross-scope relation write/read — OWNER-UNKNOWN; потенциально P2

Application helper проверяет scope endpoints, но DDL не показывает composite invariant для relation edge endpoints; read-by-ID helper также не имеет principal в видимой сигнатуре. Без публичного call path и DB permission model нельзя доказать обход. Требуется проверка всех writers/readers и DB-level invariant.

## 6. Рекомендуемые изменения архитектуры

### 6.1 Разделить факты использования

Вместо одного семантически перегруженного access event ввести отдельные факты:
- `MemoryRetrieved` — кандидат/объект вошёл в результат поиска;
- `MemoryDisclosed` — точная версия передана конкретному recipient;
- `MemoryConsumed` — получатель подтвердил обработку;
- `MemoryOutcomeRecorded` — зарегистрирован исход действия.

Предлагается append-only `MemoryUseReceipt`, привязанный к object ID + revision, hash раскрытого content, project/namespace, аутентифицированному consumer, purpose, recipient, policy version/epoch, авторизующему решению, времени и idempotency key. Подпись сервисной идентичности может подтверждать происхождение квитанции. Квитанция о disclosure не должна автоматически означать правдивость или полезность содержимого; только валидированный outcome может влиять на соответствующий utility signal по утверждённой политике.

### 6.2 Ввести последнюю точку принудительной авторизации раскрытия

Один Policy Enforcement Point должен стоять на границе реальной выдачи/dispatch. Проверяемый tuple: principal, security domain, project, namespace, purpose, recipient, object IDs/revisions и policy epoch. Изменение ACL увеличивает монотонный epoch; несовпадение cache/context epoch с текущим приводит к повторной авторизации или отказу.

`REPEATABLE READ` может обеспечить согласованный DB snapshot, но само по себе не делает внешнюю отправку атомарной с транзакцией и не гарантирует, что более поздний отзыв учтён. Для строгого revoke/disclose порядка нужна явная точка сериализации/блокировки или повторная проверка у sender непосредственно перед выдачей.

### 6.3 Развести активный граф и исторический контекст

Для sufficiency/positive evidence считать только edges, которые одновременно:
- имеют `relation_state='active'`;
- проходят временную валидность;
- имеют доступные и допустимые endpoints;
- удовлетворяют требуемому evidence/trust policy.

Исторические edges можно возвращать отдельно и маркировать как historical context. Они не должны увеличивать positive sufficiency count или участвовать в положительной оценке WMA без отдельной, утверждённой семантики.

### 6.4 Защитить связь relation edge с endpoints на уровне БД

Рассмотреть composite FK или эквивалентный trigger invariant, связывающий workspace/project/namespace самой edge с обеими карточками. Перед добавлением ограничения проверить все writers, существующие записи и миграционный порядок. Reader-by-ID должен иметь проверяемую authZ на публичной границе; сам UUID не является полномочием.

### 6.5 Сделать vector lifecycle сравнимым по версии

Деактивация, удаление point и очистка reference должны быть идемпотентными и привязанными к revision/state. Реактивация должна либо восстановить point/reference, либо явно оставить lexical-only статус до успешного re-embed. Для multi-store side effect уместен transactional outbox с повторной проверкой текущей revision; не делать вывод о транзакции между PostgreSQL и Qdrant.

## 7. Приоритеты и уровни уверенности

| ID | Приоритет | Уверенность | Finding | Состояние |
|---|---|---|---|---|
| F-01 | P2 | Средняя | Retrieval-touch усиливает долговременные access/strength/utility показатели без proof-of-use | Прямо видно; конечный ranking influence неизвестен |
| F-02 | P2 | Высокая для sufficiency condition | Любой relation_edge_count>0 может считаться structured sufficient без active-state filter | Прямо видно; downstream filtering неизвестен |
| F-03 | P2, условный | Низкая/средняя | Возможен ACL revoke race между admission и final disclosure/cache dispatch | OWNER-UNKNOWN; exploit не доказан |
| F-04 | P2 | Средняя | Vector cleanup может проиграть конкурентной реактивации и очистить ссылку | Прямой порядок операций виден; concurrency runtime не проверялся |
| F-05 | P2, условный | Низкая | Cross-scope relation write/read при обходе application helpers | DB invariant отсутствует в просмотренной DDL; обход не доказан |
| F-06 | P3 / assurance gap | Высокая | Qdrant vector/embedding/backup isolation, deletion propagation и alias topology не доказаны scope | OWNER-UNKNOWN, не подтверждённая уязвимость |
| F-07 | P3 / assurance gap | Высокая | Полный ACL predicate, cache/single-flight, sender/dispatch и WMA ranking semantics не вошли в scope | OWNER-UNKNOWN |

P0: не установлен.  
P1: не установлен в просмотренных диапазонах.  
P2: F-01, F-02 и F-04 — наблюдаемые риски; F-03 и F-05 — условные, требуют проверки недостающих call sites/runtime semantics.  
P3: F-06/F-07 — остаточные пробелы доказательств.

Приоритеты не равны формальной severity classification и могут измениться после определения attacker reachability, data sensitivity, tenant topology, external API exposure и финального WMA ranking semantics.

## 8. Остаточные неизвестные и недопустимые выводы

Следующее намеренно оставлено OWNER-UNKNOWN:
- S07 WMA ranking и фактический вес `strength`/`utility_score`;
- середина `MEMORY_CARD_READ_ADMISSION_PREDICATE` в S12 (строки 381–939);
- полный cache lookup/single-flight lifecycle, cache key/tenant binding и invalidation;
- финальный serializer/dispatch/sender и повторная authZ на recipient/purpose;
- общая конфигурация Qdrant alias/collections, payload exposure, backups, tenant partitioning и deletion propagation;
- публичные callsites для read-by-ID relation/item edge helpers;
- DB roles/privileges, прямые SQL write paths и полномочия для `amai.bulk_evidence_backfill`;
- конкурентные runtime timings, transaction isolation и revoke/delete/reactivate interleavings;
- эксплуатация сценариев и attacker reachability.

Не утверждается:
- что обнаружен cross-tenant data leak;
- что Qdrant payload напрямую выдаёт тело памяти;
- что исторические relation edges помечаются active при сериализации;
- что `strength` или `utility_score` являются trust score;
- что WMA фактически повышает memory activation в конечном ranking;
- что тестовые функции S11 защищают production;
- что helper без principal в сигнатуре доступен из публичного API без upstream authZ;
- что любой риск был воспроизведён тестом или runtime-эксплуатацией.

## 9. Проверки, изменения и sign-off

- Выполнено: static source review только перечисленных диапазонов; PRE/POST fingerprint; exact root/branch/HEAD check; повторный all-or-none lease acquire; полный lock census; AWC checkpoint revision 114.
- Не выполнено: тесты, сборка, benchmark, DB/DDL execution, Qdrant/runtime/service/host/network checks, concurrency harness, adversarial replay, deployment review.
- Изменения: product source, database, config, dependencies и runtime **не изменялись**. Единственный создаваемый артефакт — этот отчёт.
- Формальный verdict: **ограниченный review result, без implementation/security sign-off и без Gate promotion**.
- H2 transaction/resource conclusion не подменяется этим отчётом; H3 formal/oracle sign-off не заявляется.
- Gate 3 остаётся **NO-GO**; Stage B implementation остаётся **NOT STARTED**; Stage C **EXCLUDED**; POC-1 **PRE-EXECUTION HOLD**.

## 10. Предлагаемые решения H0

1. Принять F-01/F-02 как приоритетные дефекты для отдельной remediation-задачи: retrieval telemetry ≠ trusted use; inactive/historical relation ≠ positive sufficiency.
2. Поручить отдельную проверку F-03 с разрешёнными cache/single-flight/sender callsites и определением строгой семантики revoke/disclose.
3. Поручить проверку F-04/F-05 и принять решение о revision-aware vector cleanup и composite endpoint scope constraint.
4. Не менять текущую Trust plane или production runtime в рамках этого source-only review. Реализация должна иметь отдельный scope, threat model, acceptance criteria, миграционный план и concurrency/security tests.
5. Сохранить оставшиеся OWNER-UNKNOWN вопросы как явные доказательные пробелы, а не закрывать их предположениями.

---

**Итог:** видимая цепочка vector candidate → PostgreSQL admission имеет полезные защитные свойства, но retrieval side effects и учёт исторических relation edges требуют корректировки. Главные риски на границе выдачи, cache reuse и tenant topology остаются непроверенными. Этот результат пригоден для принятия решений H0 о следующих точечных аудитах/ремедиациях, но не является разрешением на выпуск или Gate 3.
