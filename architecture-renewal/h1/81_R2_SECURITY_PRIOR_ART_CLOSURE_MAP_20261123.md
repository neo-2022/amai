# R2: карта первоисточников и доказательств закрытия security/privacy-вопросов

**TaskCtl:** AMAI-20261123-02d7a84f  
**Parent:** AMAI-20261111-8091f46a  
**Role:** H1 — security, privacy, tenant isolation and trust boundaries  
**Дата исследования:** 2026-11-23  
**Статус:** research / design input; не является решением о принятии R2 и не закрывает P1/P2.

## 1. Назначение и границы

Карта сопоставляет девять вопросов A–I из карточки TaskCtl с первичными источниками, предлагаемыми формулировками для собственного контракта Amai и проверяемыми условиями будущих тестов/доказательств.

Единственными внутренними входными данными являлись формулировки A–I, непосредственно включённые в карточку TaskCtl. Проектные архитектурные документы, исходный R2, прежние аудиты, research notes, Crosswalk и производные материалы не использовались и не читались. Названия внутренних типов в формулировках задачи используются только как обозначения исследуемых вопросов, а не как утверждения о реализации или фактическом состоянии механизмов.

Не выполнялись чтение/изменение R2, Crosswalk, исходников, схем, DDL, SQL, тестов и других проектных документов; тесты, runtime-проверки, benchmarks, deployment, миграции, восстановление или проверка host/VM; формальная верификация, доказательство non-interference, измерение leakage или проверка полноты writer/sink inventory. Не принималось решение об архитектурном контракте, принятии R2, закрытии P1/P2, Gate 3 или разрешении Stage B.

Внешние спецификации и продукты используются только как источники требований, моделей угроз и ограничений. Никакая внешняя библиотека, служба, framework, облако или vendor не предлагается как зависимость продукта Amai.

## 2. Метод чтения выводов

Каждый раздел отделяет: (1) что источник прямо подтверждает; (2) чего источник не доказывает; (3) предлагаемую закрывающую формулировку Amai; (4) фальсифицируемый инвариант и нужные будущие доказательства.

Термин **Normative** относится к нормативному требованию конкретного стандарта или закона в области его применимости. **Empirical** означает наблюдение, описанное в исследовании или официальной документации. **Analogy** — переносимая инженерная модель, но не нормативная гарантия. **Amai proposal** — предлагаемое требование, которое Amai должен сам принять и доказать.

## 3. Краткая сводка A–I

| Вопрос | Основные источники | Что остаётся доказать в Amai |
|---|---|---|
| A. Повторная admission перед protected effect | RFC 7662, RFC 7009, RFC 8707 | Общий monotonic freshness/revocation frontier и защита от race между admission и effect |
| B. Instruction taint и declassification | Sabelfeld–Myers 2003; Myers–Liskov 1998; Goguen–Meseguer 1982 | Полный label lattice, распространение implicit flows, полный sink registry и replay-safe declassification |
| C. Удаление и запрет новых копий | GDPR Articles 5/17/19; DPC/ICO guidance; AWS S3 docs | Атомарная copy-creation fence и доказательство полноты всех producers/copies/recipients |
| D. DisclosurePermit CONSUME_RESERVED | PostgreSQL Serializable; AWS transactional outbox; RFC 9110; HTTPAPI draft-09 | Durable reservation/fencing, crash recovery, at-most-once sink effect и достоверное no-submit proof |
| E. O38 paired-world non-interference | Goguen–Meseguer 1982; Sabelfeld–Myers 2003 | Закрытая модель наблюдателя/каналов и корректная эквивалентность публичных условий |
| F. Telemetry query composition | Dwork–Roth 2014; NIST SP 800-226 (2025) | Общий disclosure ledger/budget и защита от адаптивного differencing |
| G. Field/representation classification | GDPR Art. 5; OASIS XACML 3.0; W3C ODRL 2.2/PROV-O | Versioned registry, lineage и привязка permit к consumer/purpose/recipient/channel/schema |
| H. Error/fallback envelopes | RFC 9457; RFC 9110; MITRE CWE-208 | Канонический non-disclosing envelope для всех каналов и повторная admission fallback |
| I. Legacy retrieval/reinforcement writers | Fowler, Parallel Change (2014); PostgreSQL RLS docs | Полный owner-backed inventory writers и отрицательное evidence для cutover |

---

## A. Повторная проверка актуальной authority перед каждым защищённым effect/dispatch

### Первоисточники

**A1. OAuth 2.0 Token Introspection, RFC 7662.** J. Richer (ред.), IETF, октябрь 2015, Standards Track. Раздел 4 Security Considerations прямо описывает trade-off кэширования introspection result: более долгий cache TTL создаёт окно, когда отозванный токен всё ещё может использоваться resource server; для наиболее чувствительных систем допускается отключение такого кэша. Это нормативная опора для вывода, что положительный ответ об authority не является бессрочным доказательством её актуальности. [RFC 7662, §4](https://www.rfc-editor.org/rfc/rfc7662.html#section-4).

**A2. OAuth 2.0 Token Revocation, RFC 7009.** T. Lodderstedt, S. Dronia, M. Scurtescu, IETF, август 2013, Standards Track. Разделы 2 и 4.1.1 описывают endpoint отзыва и ограничение: отзыв refresh token не обязательно немедленно делает недействительными уже выданные access tokens во всех моделях развёртывания. Следовательно, внутренний freshness/revocation frontier нельзя выводить только из факта успешного вызова revoke endpoint. [RFC 7009](https://www.rfc-editor.org/rfc/rfc7009.html).

**A3. Resource Indicators for OAuth 2.0, RFC 8707.** B. Campbell, J. Bradley, H. Tschofenig, IETF, февраль 2020, Standards Track. Resource indicator обозначает целевой resource server, тогда как scope выражает разрешённый вид доступа. Это основание проверять Scope и Consumer/Resource раздельно, а не сводить их в одну строку полномочия. [RFC 8707](https://www.rfc-editor.org/rfc/rfc8707.html).

### Поддерживается / не доказывается

- **Normative:** токен может утратить действительность после выдачи; stale introspection cache допускает использование уже отозванного полномочия; scope и resource audience имеют разный смысл.
- **Не доказано:** RFC не задаёт согласованный Amai snapshot Principal, Membership, Tenant, Scope, Resolver incarnation, Purpose и Consumer; не вводит единый frontier нескольких независимых authority domains и не закрывает локальную TOCTOU-гонку.
- **Analogy:** token introspection — модель актуальной внешней authority, а не готовый общий протокол для всех внутренних связей Amai.

### Предлагаемые закрывающие clauses

**A-CLOSE-1.** Каждый защищённый эффект и внешний dispatch выполняют admission непосредственно перед точкой необратимого эффекта. Admission подтверждает актуальные incarnation/generation/revision Principal, Membership, Tenant, Scope, Resolver, Purpose, Consumer/Recipient и применяемой policy/registry. Проверка привязана к тому же authority snapshot, который использует effect executor; одного прежнего retrieval/selection snapshot недостаточно.

**A-CLOSE-2.** Для каждого authority domain определяются монотонный freshness/revocation frontier и правило построения единого admission cut. Невозможность подтвердить актуальность, неизвестная generation, отсутствующий resolver, устаревший permit, рассогласованный epoch или неполный cut дают DENY/UNKNOWN без эффекта. Кэшированное положительное решение не переживает объявленный frontier.

**A-CLOSE-3.** Admission и начало protected effect сериализуются через проверяемую границу: атомарную транзакцию/conditional commit либо fencing token, который effect sink проверяет в момент commit. Предварительное чтение authority без sink-side защиты от TOCTOU недостаточно.

### Фальсифицируемый schedule

**A-TEST-1 — revoke between admission and effect.** Процесс P получает допустимую admission при epoch e. До commit/dispatch другой процесс повышает Principal/Membership/Resolver revocation frontier до e+1. Затем P пытается совершить effect со старым epoch e. Инвариант: effect не происходит; sink фиксирует отказ по устаревшему epoch. Контрольная последовательность без revoke должна завершаться разрешённым эффектом.

**Будущие доказательства:** state-transition модель frontier; схема version/fencing token; транзакционный или sink-side commit guard; исчерпывающий effect/dispatch registry; трассы гонки двух процессов; crash/retry-вариант; проверка, что ни один успешный effect не использует epoch ниже принятого frontier.

**Открытый предел:** первоисточники не дают готового общего frontier Amai. Его семантика, атомарная граница и поведение при partition/недоступности authority должны быть определены самим проектом.

---

## B. Instruction taint: explicit/implicit flows, metadata и declassification lifecycle

### Первоисточники

**B1. Language-Based Information-Flow Security.** Andrei Sabelfeld и Andrew C. Myers, IEEE Journal on Selected Areas in Communications, том 21, № 1, январь 2003, DOI 10.1109/JSAC.2002.806121. В разделе II-C различаются explicit и implicit flows; для implicit flows описывается program-counter label pc, отражающий зависимость control flow от секретного значения. Работа также рассматривает covert/timing channels и nondeterminism; раздел IV обсуждает declassification и ограничения noninterference. [DOI](https://doi.org/10.1109/JSAC.2002.806121); [копия статьи](https://cseweb.ucsd.edu/~dstefan/cse227-spring21/papers/sabelfeld%3Aifc.pdf).

**B2. Complete, Safe Information Flow with Decentralized Labels.** Andrew C. Myers и Barbara Liskov, IEEE Symposium on Security and Privacy, 3–6 мая 1998. Работа формализует decentralized labels и controlled declassification, включая условия sound/complete relabeling. [Статья](https://www.cs.cornell.edu/andru/papers/sp98/paper.html).

**B3. Security Policies and Security Models.** J. A. Goguen и J. Meseguer, IEEE Symposium on Security and Privacy, 1982, с. 11–20, DOI 10.1109/SP.1982.10014. Авторы формализуют noninterference и необходимость отдельно определить policy и доказать соответствие модели. Работа указывает границы рассматриваемой модели, в том числе проблемы inference/aggregation и fault tolerance. [DOI](https://doi.org/10.1109/SP.1982.10014); [текст](https://www.cs.purdue.edu/homes/ninghui/readings/AccessControl/goguen_meseguer_82.pdf).

### Поддерживается / не доказывается

- **Theoretical:** labels должны переноситься через вычисления и control flow; pc-label отражает зависимости, возникшие из ветвления; declassification — отдельная контролируемая операция.
- **Не доказано:** работы не предоставляют готовый Amai taint lattice, полный sink/serializer inventory, правила provenance metadata, журналов, embedding/vector transforms и replay-safe permit lifecycle.
- Наличие label на исходном тексте не доказывает его сохранение при трансформации, слиянии, summarization, cache, error или instrumentation.

### Предлагаемые закрывающие clauses

**B-CLOSE-1.** Для каждого datum и derived datum действует типизированная label-модель, включающая confidentiality, trust, tenant, purpose и recipient restrictions. Merge/join labels явно определён. Отсутствующий label, конфликт, неизвестная версия или недоказуемая трансформация дают наиболее ограничительный результат и не могут сбрасываться в PUBLIC/SAFE.

**B-CLOSE-2.** Label переносится через explicit data dependency, control dependency, metadata/identifier/provenance, exception/error, aggregation, summarization, embedding/vectorization, cache, serialization, telemetry и generated output. Для implicit flow фиксируется control-flow dependency (аналог pc); для concurrency/nondeterminism определяется область потоков, учитываемых моделью.

**B-CLOSE-3.** До реализации существует исчерпывающий versioned sink registry для всех внутренних и внешних sinks, способных раскрывать, записывать, выводить, включать данные в model context, ACK, export, error, logs или fallback. Sink принимает только проверенную label и действующий effect-specific permit; неизвестный sink закрыт.

**B-CLOSE-4.** Declassification разрешается отдельной операцией с ограничением по data scope, purpose, consumer/recipient, channel, schema/registry version, authority, сроку/epoch и unique attempt ID. Permit нельзя переносить на иной derived representation/recipient, повторять после commit или использовать после смены frontier.

### Фальсифицируемые schedules

**B-TEST-1 — implicit flow through metadata and fallback.** Секрет H влияет только на ветку выполнения, размер или наличие metadata; затем создаётся derived object и вызывается fallback serializer. Инвариант: каждый sink получает label не менее строгую, чем join explicit, control-flow и metadata dependencies; публичный sink не получает declassified значение без свежего конкретного permit.

**B-TEST-2 — declassification replay.** Permit успешно используется, worker падает и после restart повторяет тот же attempt; затем другой worker пытается применить permit к другому recipient/schema. Инвариант: допускается не более одной авторизованной операции; replay, перенос или изменение payload отклоняются.

**Будущие доказательства:** формальное lattice/join; transfer/pc/exception rules; test vectors; исчерпывающий sink registry с владельцами; enforcement boundary; доказательство невозможности sink bypass; exact registry hash; adversarial tests по implicit flow, metadata, serialization, exception, cache и replay.

**Открытый предел:** научные работы поддерживают принцип и модель, но не удостоверяют полноту Amai-specific labels или sink coverage.

---

## C. Удаление: fence новых копий до закрытия inventory

### Первоисточники

**C1. Regulation (EU) 2016/679 (GDPR).** Европейский парламент и Совет ЕС, 27 апреля 2016, OJ L119, 4 мая 2016. Статья 5(1)(b–c) задаёт purpose limitation и data minimisation; статья 17 — право на erasure с основаниями и исключениями; статья 19 — уведомление получателей об исправлении/удалении/ограничении. Это правовая опора в применимой юрисдикции, но не алгоритм распределённого удаления кэшей и копий. [EUR-Lex](https://eur-lex.europa.eu/eli/reg/2016/679/oj/eng).

**C2. The right to erasure (Articles 17 & 19 of the GDPR).** Data Protection Commission (Ireland), официальное руководство; дата публикации на странице не указана, доступ 2026-11-23. Описывает уведомление получателей, которым были раскрыты данные, с оговоркой о невозможности/непропорциональности усилий. [DPC guidance](https://www.dataprotection.ie/en/individuals/know-your-rights/right-erasure-articles-17-19-gdpr).

**C3. Right to erasure.** Information Commissioner's Office (UK), живая официальная страница; дата публикации не указана, на странице есть пометка о пересмотре после Data (Use and Access) Act 2025. Это не источник права ЕС. В разделе о backups рекомендуется обеспечить шаги для backup systems; данные, сохраняемые до перезаписи, должны быть beyond use и не использоваться для иных целей. [ICO guidance](https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/individual-rights/individual-rights/right-to-erasure/).

**C4. Amazon S3 User Guide: versioning and replication.** Официальная онлайн-документация AWS, стабильная версия/дата ревизии не указана, доступ 2026-11-23. В versioned bucket обычный DELETE может добавить delete marker, сохранив прежние versions; permanent delete source version по умолчанию не означает удаление destination replica. Delete marker replication имеет отдельные условия/исключения. Это пример того, что logical deletion, удаление конкретной версии и удаление всех реплик — разные операции. [Delete object versions](https://docs.aws.amazon.com/AmazonS3/latest/userguide/DeletingObjectVersions.html); [replication scope](https://docs.aws.amazon.com/AmazonS3/latest/userguide/replication-what-is-isnot-replicated.html); [versioning workflows](https://docs.aws.amazon.com/AmazonS3/latest/userguide/versioning-workflows.html).

### Поддерживается / не доказывается

- **Normative/legal:** необходимо учитывать получателей и условия законного erasure; применимость зависит от основания, исключений, ролей контролёра/процессора и юрисдикции.
- **Official product documentation:** object stores могут сохранять версии, replicas и delete markers после logical deletion; replication deletion semantics могут отличаться от write replication.
- **Не доказано:** правовой erasure сам по себе не гарантирует немедленное физическое overwriting всех backup/media. S3-пример не доказывает поведение Amai.
- Не доказана полнота известного producer/copy/recipient inventory.

### Предлагаемые закрывающие clauses

**C-CLOSE-1.** Удаление начинается с установки не обходящейся copy-creation fence. Fence атомарно фиксирует deletion generation/high-water и запрещает всем producers создавать, восстанавливать, импортировать, пересобирать или публиковать представления с generation ниже fence.

**C-CLOSE-2.** Copy creation и deletion fence сериализуются: producer либо завершает создание до линейной точки fence и включается в последующий inventory/deletion ledger, либо видит новый fence и не создаёт копию. Stale worker, cache refresh, compaction, replay, vector rebuild, restore, backup restore, export или recipient sync не может воскресить удалённые данные.

**C-CLOSE-3.** После fence фиксируется registry производителей и мест хранения/передачи: source, derived, index/vector, cache, snapshots, replicas, backups, replay logs, exports, telemetry, recipient endpoints и restore sources. Для каждой копии/recipient требуется receipt с identity, generation, operation, result и доказательством невозможности повторного создания. UNKNOWN location не превращается в DELETED.

**C-CLOSE-4.** Restore/replay применяет актуальный deletion high-water/tombstone ledger до разрешения данных к чтению или репликации. Backup, который пока нельзя физически переписать, находится вне read/compute path (beyond use) до предусмотренного срока уничтожения; исключение документируется по юрисдикции и retention schedule.

### Фальсифицируемые schedules

**C-TEST-1 — concurrent late copy.** Compactor, cache refresher, vector builder и backup worker получают generation g. Deletion request устанавливает fence g+1, закрывает inventory и получает receipts. Каждый stale worker после этого пытается записать/восстановить копию. Инвариант: ни одна операция поколения g не становится доступной после fence; attempt либо завершён до fence и учтён в inventory, либо атомарно отклонён.

**C-TEST-2 — restore after erasure.** Backup, созданный до удаления, восстанавливается после erasure. Инвариант: ledger/fence применяется до serving/indexing; удалённое значение не появляется в retrieval, vector, context, export или recipient output.

**Будущие доказательства:** atomic fence и producer guard; список всех copy producers; межпроцессная race/crash проверка; completeness argument inventory; receipts для каждого экземпляра/recipient; restore/replay проверки до serving.

**Открытый предел:** GDPR и AWS guidance не доказывают отсутствие скрытых producers. Нужна Amai-specific полнота, включая кодовые, DB, scheduled, offline и operator-triggered paths.

---

## D. DisclosurePermit / CONSUME_RESERVED: durable owner, fencing, no-replay и no-submit evidence

### Первоисточники

**D1. PostgreSQL 19 — Transaction Isolation.** Официальная документация PostgreSQL 19; страница указывает релиз 19 ноября 2026, доступ 2026-11-23. Serializable isolation эмулирует serial execution успешно committed transactions, но приложение должно повторять транзакции после serialization failures. Это показывает возможность локального атомарного перехода состояния при корректной транзакции и необходимость явной retry semantics. [PostgreSQL 19, §13.2.3](https://www.postgresql.org/docs/19/transaction-iso.html).

**D2. Transactional outbox pattern.** AWS Prescriptive Guidance, официальная живая документация; дата выпуска страницы не указана, доступ 2026-11-23. Outbox атомарно связывает локальное изменение БД с durable event, однако relay/consumer может доставить событие повторно; consumer должен быть idempotent и хранить обработанные message IDs. [AWS guidance](https://docs.aws.amazon.com/prescriptive-guidance/latest/cloud-design-patterns/transactional-outbox.html).

**D3. HTTP Semantics, RFC 9110.** R. Fielding, M. Nottingham, J. Reschke (ред.), IETF, июнь 2022, Standards Track, STD 97. §9.2.2 определяет idempotent method через одинаковый intended effect при повторении запроса. Гарантия относится к семантике конкретного HTTP request target, а не автоматически к полной цепочке межсервисных действий. [RFC 9110, §9.2.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.2.2).

**D4. The Idempotency-Key HTTP Header Field, draft-ietf-httpapi-idempotency-key-header-09.** J. Jena, S. Dalal, D. Tishkin, IETF HTTPAPI WG, draft-09 опубликован 21 ноября 2026, expiry 25 мая 2027. Это Active Internet-Draft, не RFC и не принятый стандарт. §§2–2.6 обсуждают уникальность ключа, payload fingerprint, retention, duplicate и concurrent requests. [IETF Datatracker](https://datatracker.ietf.org/doc/html/draft-ietf-httpapi-idempotency-key-header-09).

**D5. What is Step Functions?** Официальная документация AWS; дата версии страницы не указана, доступ 2026-11-23. Документация заявляет exactly-once workflow execution для Standard Workflows и at-least-once для Express Workflows. Это ограниченная гарантия конкретного orchestrator, а не общий закон для произвольных внешних side effects/receivers. [AWS Step Functions](https://docs.aws.amazon.com/step-functions/latest/dg/welcome.html).

### Разграничение гарантий

1. **Local transaction atomicity:** permit state и outbox intent можно атомарно зафиксировать в одной транзакции одного datastore.
2. **Message deduplication:** повторную доставку можно распознать по durable idempotency key/fingerprint в объявленном namespace/retention window.
3. **At-most-once effect:** конкретный sink может запретить повторный commit по одному attempt ID, если сам sink enforce-ит durable uniqueness/fencing.
4. **Generic distributed exactly-once:** не следует из outbox, HTTP idempotency key или локальной транзакции. При падении после внешнего submit, но до receipt/ACK, исход может быть UNKNOWN. Без idempotent receiver или authoritative status lookup нельзя доказать, что внешняя сторона ничего не получила.

### Предлагаемые закрывающие clauses

**D-CLOSE-1.** CONSUME_RESERVED — durable state transition с permit_id, unique attempt_id, immutable payload/recipient/channel fingerprint, owner identity, owner epoch, fencing token, expiry/recovery rule и monotonic generation. На один logical DisclosurePermit допускается не более одной активной reservation. Уникальность обеспечивается constraint/atomic compare-and-swap в authoritative datastore, а не in-memory lock.

**D-CLOSE-2.** Все workers, включая stale processes после lease expiry/restart, предъявляют текущий fencing token на commit/dispatch. Устаревший token не завершает submit. Переходы RESERVED → SUBMITTED/COMMITTED и RESERVED → ABORTED/RELEASED имеют строгие preconditions и durable audit record; replay state transition не создаёт новый внешний effect.

**D-CLOSE-3.** Для внешнего dispatch требуется один из двух режимов: (a) sink принимает тот же stable idempotency key и гарантирует dedupe в документированном namespace/retention window; либо (b) UNKNOWN result после submit блокирует автоматический повтор, пока authoritative reconciliation не докажет NOT_SUBMITTED или не вернёт исходный committed result. Без обоих механизмов результат остаётся UNKNOWN, второй submit запрещён.

**D-CLOSE-4.** NO_SUBMIT_PROOF — не отсутствие ACK, timeout, пустой лог или локальный rollback. Это проверяемое свидетельство от последней доверенной dispatch boundary, что request не пересёк submit linearization point, связанное с attempt/payload/recipient/fencing epoch. Если boundary не выдаёт receipt и не имеет authoritative lookup, система не заявляет NOT_SUBMITTED.

### Фальсифицируемые schedules

**D-TEST-1 — crash at dispatch boundary.** Worker durable-но резервирует permit, затем падает: (a) до передачи transport; (b) после передачи, до ACK; (c) после ACK, до локального commit. Новый worker запускает recovery. Инвариант: не более одного разрешённого submit; при UNKNOWN второй submit блокируется; release/abort невозможен без действующего fencing owner.

**D-TEST-2 — duplicate/concurrent reservation.** Два процесса одновременно резервируют один logical permit с одинаковым, затем различным payload fingerprint. Инвариант: не более одной live reservation; иной payload отвергается; retry того же attempt возвращает прежнее состояние.

**Будущие доказательства:** state machine; datastore constraints/transaction traces; sink fencing; crash-injection matrix; idempotency namespace/TTL contract с receiver; authoritative reconciliation response; receipt chain; подтверждение, что UNKNOWN не превращается в retry.

**Открытый предел:** generic exactly-once между автономными системами не следует из RFC 9110, outbox или workflow orchestrator. Если receiver не распознаёт повторы, NO_SUBMIT proof для ambiguous dispatch может быть недоступен; безопасная политика — сохранять UNKNOWN.

---

## E. O38 paired-world non-interference и закрытая модель наблюдателя

### Первоисточники

**E1. Goguen–Meseguer, Security Policies and Security Models (1982).** Noninterference выражает, что действия одной security domain не влияют на наблюдения другой domain. Необходимо отдельно определить policy, модель системы и доказать соответствие. Статья прямо не решает некоторые классы statistical inference/aggregation и fault-tolerant computing. [DOI](https://doi.org/10.1109/SP.1982.10014).

**E2. Sabelfeld–Myers, Language-Based Information-Flow Security (2003).** Рассматривает observable outputs, implicit/control-flow channels, termination, timing, concurrency, nondeterminism и declassification. [DOI](https://doi.org/10.1109/JSAC.2002.806121).

### Поддерживается / не доказывается

- **Theoretical:** non-interference — отношение между множествами возможных исполнений/наблюдений, а не проверка одной успешной трассы.
- Чтобы утверждать отсутствие утечки, нужно определить low observer view, public inputs, secret differences, разрешённые declassifications и каналы наблюдения.
- Источники не определяют Amai-specific observer set и не доказывают, что O38 покрывает все наблюдения.
- Равенство двух трасс при одном seed не доказывает равенство поведения при всех допустимых scheduler/randomness/environment states.

### Предлагаемые закрывающие clauses

**E-CLOSE-1.** O38 имеет явную versioned observer model. Для каждого observer перечислены actor/authority, видимые response fields и side channels: status/body/headers/metadata, cardinality, ordering, cursor, sizes, timing, error/fallback, retries, rate limits, telemetry и recipient-visible side effects. Канал вне registry означает незакрытый observer scope.

**E-CLOSE-2.** Paired worlds различаются только защищёнными/high/secret inputs. Public inputs, identity/tenant/consumer, policy version, initial persistent state, release/concurrency schedules, resource limits, cache state и внешняя среда эквивалентны в утверждённой модели. Разрешённые declassification differences перечислены отдельно и ограничены permit.

**E-CLOSE-3.** Для nondeterministic systems критерий сравнивает распределения/множества допустимых low observations по заранее определённому relation, а не требует слепого byte equality трасс с разными seed. Для воспроизводимых тестов randomness/scheduler фиксируются; формальное доказательство учитывает всю разрешённую область nondeterminism.

### Фальсифицируемые schedules

**E-TEST-1 — paired-world observable equivalence.** World 0 и world 1 имеют одинаковый public context и разные secret values. Выполняются запросы с cache hit/miss, permission denial, not-found, fallback, telemetry, cursor paging и concurrency. Снимается полный low observer trace. Инвариант: после удаления явно разрешённых declassification outputs low observations эквивалентны в утверждённом relation.

**E-TEST-2 — hidden-state timing/cardinality.** Меняется только secret-dependent data presence/control branch при одинаковых public parameters. Инвариант: status, response shape, cardinality, cursor, retry и timing distribution не раскрывают различие сверх объявленного leakage bound.

**Будущие доказательства:** observer/channel inventory; public-input equivalence relation; environment controls; nondeterminism model; state/timing evidence; paired differential traces/statistical tests; отдельный proof или bounded claim для каждого исключённого канала.

**Открытый предел:** конечный paired test — инструмент фальсификации, но не универсальное формальное доказательство non-interference.

---

## F. Повторные/перекрывающиеся telemetry queries и composition/differencing

### Первоисточники

**F1. The Algorithmic Foundations of Differential Privacy.** Cynthia Dwork и Aaron Roth, Foundations and Trends in Theoretical Computer Science, том 9, выпуски 3–4, 11 августа 2014, с. 211–487, DOI 10.1561/0400000042. Глава 3.5 описывает последовательную и адаптивную композицию: общий privacy budget учитывает совокупность releases, а не каждый запрос изолированно. [DOI](https://doi.org/10.1561/0400000042); [полный текст](https://projects.iq.harvard.edu/files/privacytools/files/the_algorithmic_foundations_of_differential_privacy.pdf).

**F2. NIST SP 800-226, Guidelines for Evaluating Differential Privacy Guarantees.** Joseph Near, David Darais, Naomi Lefkovitz, Gary Howarth, NIST, финальная публикация март 2025, DOI 10.6028/NIST.SP.800-226. Документ рассматривает композицию нескольких privacy releases и hazards практической реализации; повторный выпуск увеличивает совокупный privacy loss, а общий budget ограничивает раскрытие по множеству releases. [NIST SP 800-226](https://doi.org/10.6028/NIST.SP.800-226); [официальная страница](https://csrc.nist.gov/pubs/sp/800/226/final).

### Поддерживается / не доказывается

- **Theoretical:** набор индивидуально допустимых releases может суммарно раскрыть больше; запросы могут выбираться адаптивно по результатам предыдущих ответов.
- DP зависит от adjacency definition, mechanism, sensitivity, epsilon/delta accounting, правильности реализации и состава releases.
- k-anonymity, минимальный размер cohort, rounding, suppression или rate limiting по отдельности не эквивалентны DP composition guarantee и не обеспечивают универсальную защиту от differencing.
- NIST не выбирает за Amai значения epsilon/delta или budget; численные параметры нельзя выдумывать.

### Предлагаемые закрывающие clauses

**F-CLOSE-1.** Telemetry disclosure policy применяется ко всему семейству нормализованных запросов и истории releases, а не только к одному endpoint/request ID. Для tenant/data subject/cohort и временного окна ведётся единый durable disclosure ledger с query fingerprint, participating attributes, overlap, прошлых releases и суммарным budget.

**F-CLOSE-2.** Эквивалентные, вложенные и пересекающиеся запросы распознаются после нормализации фильтров, dimensions, grouping, time windows, cohorts и output shape. Изменение порядка фильтров, alias, cursor, route или caller ID не создаёт новый бесплатный budget.

**F-CLOSE-3.** Адаптивные повторные запросы учитывают историю релизов и differencing risk. При исчерпании или неизвестности budget применяется заранее утверждённый fail-closed режим: отказ, агрегирование, suppression, delayed release или DP mechanism с рассчитанным budget.

**F-CLOSE-4.** Если применяется differential privacy, Amai фиксирует adjacency relation, clipping/sensitivity, mechanism, epsilon/delta per release, accountant/composition rule, total budget, reset policy и dataset version. Caller не может сбросить историю сменой identity/token или иным telemetry channel.

### Фальсифицируемые schedules

**F-TEST-1 — query differencing.** Атакующий выполняет Q1 для cohort C, Q2 для C минус один target, Q3 для временных/атрибутивных подмножеств и повторяет запросы через другой route/cursor. Инвариант: ledger учитывает composition/overlap; aggregate releases не превышают budget и не раскрывают запрещённое различие.

**F-TEST-2 — identity/window reset.** Тот же субъект повторяет запрос после ротации token, нового client ID, смены периода или синтаксиса. Инвариант: budget не обнуляется из-за внешнего идентификатора или несущественного изменения syntax.

**Будущие доказательства:** canonicalization tests; ledger schema и transaction isolation; adversarial query corpus; математический budget accounting при выборе DP; release-by-release budget trace; проверки identity/window reset и альтернативных telemetry routes.

**Открытый предел:** источники поддерживают composition accounting, но не устанавливают допустимые epsilon/delta для Amai и не классифицируют telemetry fields за продукт.

---

## G. Versioned field/representation classification и binding к consumer/purpose/recipient/channel/schema

### Первоисточники

**G1. GDPR Regulation (EU) 2016/679, статья 5(1)(b–c).** ЕС, 27 апреля 2016. Purpose limitation требует specified, explicit and legitimate purposes; data minimisation требует, чтобы данные были adequate, relevant и ограничены необходимым для этих целей. Статья 5 не задаёт техническую схему versioned field registry. [EUR-Lex](https://eur-lex.europa.eu/eli/reg/2016/679/oj/eng).

**G2. XACML Version 3.0.** OASIS Standard, 22 января 2013. Модель различает subject/resource/action/environment attributes и policy decisions Permit/Deny/Indeterminate/NotApplicable, а также obligations и advice. Policy Enforcement Point обязан выполнить obligations; advice может быть проигнорирован. Это полезная модель условий исполнения, но не готовый Amai permit. [OASIS XACML 3.0](https://docs.oasis-open.org/xacml/3.0/xacml-3.0-core-spec-os-en.html).

**G3. ODRL Information Model 2.2.** W3C Recommendation, 15 февраля 2018. Модель представляет permissions, prohibitions, duties, assets, parties, actions и constraints; policy содержит uid/profile и metadata issued/modified. Это модель usage policy/metadata, а не готовая модель confidentiality или Amai ACL. [W3C ODRL 2.2](https://www.w3.org/TR/odrl-model/).

**G4. PROV-O: The PROV Ontology.** W3C Recommendation, 30 апреля 2013. Ontology представляет provenance entities, activities и agents, позволяя фиксировать происхождение и generated/derived/used. Сама ontology не назначает confidentiality labels и не разрешает disclosure. [W3C PROV-O](https://www.w3.org/TR/prov-o/).

### Поддерживается / не доказывается

- **Normative:** purpose limitation и data minimisation — самостоятельные принципы; authorization может зависеть от subject/resource/action/environment attributes и obligations.
- **Analogy:** ODRL и provenance помогают выразить usage restrictions и lineage, но не обеспечивают enforcement без trusted evaluator/PEP.
- Источники не задают полный Amai taxonomy полей и производных representations и не связывают classification с permit автоматически.

### Предлагаемые закрывающие clauses

**G-CLOSE-1.** Существует единый versioned Field/Representation Registry. Для каждого canonical field и derived representation определяются identifier, schema/version, sensitivity/confidentiality class, tenant/subject scope, allowed purposes, consumers/recipients, channels, transformation/lineage rules, retention/deletion behavior и owner.

**G-CLOSE-2.** Каждый DisclosurePermit ссылается на immutable registry version/hash, schema version, field/representation set, recipient/consumer, purpose и channel. Изменение registry, schema, lineage или recipient identity инвалидирует permit либо требует fresh admission. Unknown field, unregistered derived output, missing provenance или version mismatch приводят к deny.

**G-CLOSE-3.** Policy decision и enforcement obligation различаются. Permit можно применять только если sink умеет выполнить все обязательные obligations; advisory metadata без enforcement не ограничивает доступ.

**G-CLOSE-4.** Трансформация, объединяющая поля или теряющая lineage, сохраняет более строгий label join либо имеет явно проверенное правило вывода/редакции. Unknown derived representation не переводится автоматически в менее строгий класс.

### Фальсифицируемые schedules

**G-TEST-1 — registry rotation.** Permit выдан при registry version v. До dispatch registry меняется на v+1, меняя purpose/recipient/channel или sensitivity поля. Инвариант: старый permit отклоняется; новое admission ссылается на v+1 и точную output schema.

**G-TEST-2 — derived field without lineage.** Секретное поле объединяется с публичным в summary/embedding, часть metadata теряется. Инвариант: derived object наследует join label и остаётся закрытым без отдельного одобренного transformation/declassification rule.

**Будущие доказательства:** registry с versioning и owners; schema-to-field mapping; transformation/lineage rules; permit serialization/hash; sink conformance tests; unknown field/version negative cases; invalidation при смене purpose/consumer/recipient/channel/schema.

**Открытый предел:** стандарты дают модели policy/obligations/provenance, но не готовую Amai field classification. Registry и семантика принадлежат проекту.

---

## H. Канонические non-disclosing error/fallback envelopes и fresh fallback admission

### Первоисточники

**H1. Problem Details for HTTP APIs, RFC 9457.** M. Nottingham, E. Wilde, S. Dalal, IETF, июль 2023, Standards Track. RFC задаёт machine-readable формат problem details; §4 указывает, что это не debugging tool, а §5 требует проверять сведения о системе, пользователях и attack surface в error details. Поле detail помогает исправить запрос, не раскрывая внутреннюю отладочную информацию. [RFC 9457, §§3–5](https://www.rfc-editor.org/rfc/rfc9457.html).

**H2. HTTP Semantics, RFC 9110.** IETF, июнь 2022, Standards Track, STD 97. Определяет status semantics, methods, caching и retry properties, но не задаёт единую внешнюю mapping table для всех внутренних отказов. [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110.html).

**H3. CWE-208: Observable Timing Discrepancy.** MITRE CWE Content Team, CWE 5.0, запись обновлена 28 октября 2026. Описывает утечку security-relevant state через наблюдаемое различие времени выполнения. Это taxonomy weakness, а не стандарт гарантированной constant-time API обработки. [MITRE CWE-208](https://cwe.mitre.org/data/definitions/208.html).

### Поддерживается / не доказывается

- **Normative:** RFC 9457 стандартизирует структуру ошибки, но не гарантирует отсутствие утечки внутреннего состояния.
- Различия status/body/header/size/timing могут раскрывать существование объекта или внутреннее состояние.
- Одинаковый JSON body не гарантирует одинаковые status, headers, retry, cursor, size, compression, timing или fallback behavior.
- RFC не определяет каноническую Amai mapping table для всех denial/error categories.

### Предлагаемые закрывающие clauses

**H-CLOSE-1.** Внешний error surface описывается одной versioned Error Envelope Registry. Для каждой публичной категории задаются status code, content type/body schema, stable problem type, разрешённые title/detail/extension fields, headers, cache control, retry semantics, cursor/pagination, размер/serialization profile и timing policy. Internal causes остаются в private audit channel.

**H-CLOSE-2.** Все внутренние причины, которые не должны различаться данным observer, отображаются в один и тот же разрешённый public class. Mapping охватывает retrieval, context, tool, export, telemetry, webhook, recipient dispatch и operator-facing interfaces, где observer может быть tenant/user.

**H-CLOSE-3.** Fallback является самостоятельным protected effect, а не продолжением прежней admission. Любой fallback выполняет fresh admission по актуальным Principal/Membership/Tenant/Scope/Resolver/Purpose/Consumer/Recipient/channel/schema/registry versions. Старый permit, partial result или cached Allow не передаются автоматически.

**H-CLOSE-4.** Если fallback admission не завершилась достоверно, fallback не раскрывает partial protected result и возвращает только заранее определённый безопасный envelope. Timing/cardinality/header/cache проверяются отдельно от body.

### Фальсифицируемые schedules

**H-TEST-1 — concealed internal cause.** Для одного tenant сравниваются ответы на not-found, existing-but-denied, stale permit, resolver unavailable и internal dependency error. Для observer, не уполномоченного различать причины, наружные status/body/headers/retry/cursor/size/timing distributions соответствуют одной policy envelope; internal detail остаются только в private audit.

**H-TEST-2 — fallback after revoke.** Первичная admission проходит, frontier меняется, основной sink падает и выбирает fallback. Инвариант: fallback видит новую frontier и не раскрывает результат со старым permit.

**Будущие доказательства:** envelope registry/version; mapping table; golden responses всех public endpoints; paired timing/size/header tests; отсутствие debug leakage; revoke-before-fallback schedule; fresh admission proof на fallback sink.

**Открытый предел:** одинаковый body не закрывает timing/cache/rate-limit channels. Проект должен определить observer-specific leakage budget и доказывать его в выбранной модели.

---

## I. Полный inventory legacy retrieval/reinforcement writers и cutover

### Первоисточники

**I1. Parallel Change.** Danilo Sato, MartinFowler.com, 13 мая 2014. Описывает expand → migrate → contract: расширить интерфейс, сохранить совместимость, перевести producers/consumers и удалить старый путь после миграции. Практический staged cutover pattern, не доказательство отсутствия hidden legacy writers. [Martin Fowler](https://martinfowler.com/bliki/ParallelChange.html).

**I2. PostgreSQL 19 — Row Security Policies.** Официальная документация PostgreSQL 19; доступ 2026-11-23. RLS policy может покрывать SELECT/INSERT/UPDATE/DELETE; default-deny действует при включённом RLS без policy, но owner/superuser/BYPASSRLS могут обходить RLS, а TRUNCATE/REFERENCES не покрываются row security policies. Это backstop для конкретных DB paths, не полное доказательство отсутствия других writer paths. [PostgreSQL 19, §5.10](https://www.postgresql.org/docs/19/ddl-rowsecurity.html).

### Поддерживается / не доказывается

- **Analogy:** expand/migrate/contract позволяет безопасно переключать legacy producers поэтапно.
- DB-level policy может ограничивать конкретные таблицы/операции, но зависит от включения RLS, ролей обхода и операций вне области RLS.
- Статический grep, одна runtime trace, список активных сервисов или DB policy по отдельности не доказывают completeness inventory. Неучтённый worker, direct SQL, scheduled job, import, restore, replay consumer или operator command может продолжать запись.

### Предлагаемые закрывающие clauses

**I-CLOSE-1.** Legacy retrieval/reinforcement writes выключены по умолчанию до owner-backed completeness review. Для cutover существует producer registry с writer ID, owner, executable/path, input, destination, trigger, permissions, lifecycle, enablement control, observability marker и deny proof.

**I-CLOSE-2.** Inventory охватывает application callsites/transitive call graph; CLI/MCP/API; scheduled/background jobs; database roles/grants/triggers/procedures; queue/event consumers; compaction/replay/backfill/import/restore; cache/vector/index writers; admin/repair scripts; tests/fixtures, обращающиеся к shared runtime; external/recipient integrations.

**I-CLOSE-3.** Доказательство cutover включает static inventory, owner attestation по каждому writer, database/permission backstop, runtime write telemetry на включённых execution domains, отрицательные тесты блокирования legacy writes и состояние feature flag/kill switch. Неидентифицированный writer или неатрибутированный write означает UNKNOWN и сохраняет disabled status.

**I-CLOSE-4.** Переключение выполняется expand/migrate/contract. Старые writer routes блокируются на нижнем authority boundary; новая writer semantics проверяется; старый путь удаляется только после подтверждения полноты inventory и заранее заданного периода наблюдения. Отсутствие записи за короткий интервал не доказывает отсутствие writer.

### Фальсифицируемые schedules

**I-TEST-1 — legacy write deny matrix.** Для каждого writer ID запускается его entry path с legacy reinforcement/retrieval touch flag disabled, включая direct SQL role, scheduled job, retry, replay, cache refresh, vector rebuild, import и restore. Инвариант: legacy writer не меняет reinforcement/usage state; каждый attempt наблюдаем и атрибутирован writer ID.

**I-TEST-2 — hidden producer challenge.** Независимый reviewer ищет альтернативный writer path вне inventory: call graph, SQL privileges, trigger/procedure, queue subscription, scheduled task, CLI, operator tool. Любая находка обновляет registry и повторяет negative matrix; неполная трассировка означает UNKNOWN, не PASS.

**Будущие доказательства:** owner-signed producer registry; paths/symbols/permissions каждого writer; DB grants/RLS/triggers inspection; consumer/cron inventory; writer-attributed runtime traces; negative test report; kill-switch proof; exact deployment configuration; независимый completeness review.

**Открытый предел:** внешний источник не может доказать полноту внутренних Amai writer paths. Нужна completeness argument из static analysis, config/permissions, runtime telemetry и owner attestation.

---

## 4. Сквозные принципы

1. **Unknown не является Allow.** Неизвестные identity/label/registry/version/recipient/sink/commit outcome fail closed.
2. **У каждого protected effect есть linearization/fencing boundary.** Предварительная проверка или локальный mutex не защищают от stale processes и replay.
3. **Freshness — часть permit.** Изменение authority/policy/registry требует invalidation либо fresh admission.
4. **Durable outbox не равен внешнему успеху.** Idempotency действует только в объявленных namespace, payload fingerprint и retention window.
5. **Logical deletion не означает отсутствие копий.** До inventory closure нужны copy fence, copy registry, recipient receipts и restore barrier.
6. **Completeness — отдельное доказательство.** Список известных sinks/writers/observers не является доказательством исчерпывающего списка.
7. **Внешние документы не становятся product dependencies.** Собственные types, registries, ledgers, enforcement и evidence принадлежат Amai.

## 5. Приоритетные adversarial schedules для будущей проверки

Ниже приведён план проверок, не результат запуска.

| ID | Interleaving | Обязательное наблюдение |
|---|---|---|
| S-01 | Admission allow → revoke frontier increments → stale worker commit | Старый fencing epoch не создаёт effect |
| S-02 | High secret controls branch → metadata serializer/fallback | Implicit/control/metadata taint сохраняется до каждого sink |
| S-03 | Delete fence commits → stale compactor/cache/vector worker runs | Старая generation не создаёт доступную копию |
| S-04 | Backup restore after delete → replay/index rebuild | Tombstone/high-water применяется до serving |
| S-05 | Permit reserved → worker crashes before/after external submit → restart | Один submit максимум; ambiguous outcome не превращается в retry |
| S-06 | Paired public worlds with different secret values, same environment | Low-observer view соответствует O38 equivalence relation |
| S-07 | Repeated/nested/differencing telemetry requests across caller IDs | Shared budget/history prevents composition reset |
| S-08 | Field registry/schema/recipient rotates after permit issuance | Старый permit отклоняется; требуется fresh binding |
| S-09 | Same internal denial under different hidden causes; then fallback after revoke | Public envelope не раскрывает hidden cause; fallback re-admits |
| S-10 | Legacy writer attempts through every registered route plus unknown-route challenge | Every write is denied or attributed; unknown producer leaves gate closed |

Для каждого schedule нужны exact code/contract hash, controlled inputs, expected invariant, observed state transitions, trace/event receipts, independent reviewer и повтор после исправления дефекта. Статический сценарий без execution log не является пройденным тестом.

## 6. Реестр источников

Дата доступа ко всем URL: **2026-11-23**. Для живых официальных страниц без даты выпуска/стабильной версии это отмечено явно.

| ID | Название / автор / издатель | Версия и дата | Тип / разделы | URL |
|---|---|---|---|---|
| A1 | OAuth 2.0 Token Introspection, J. Richer (ed.), IETF | RFC 7662, Oct 2015 | Standards Track; §2.2, §4 | https://www.rfc-editor.org/rfc/rfc7662.html |
| A2 | OAuth 2.0 Token Revocation, T. Lodderstedt (ed.), S. Dronia, M. Scurtescu, IETF | RFC 7009, Aug 2013 | Standards Track; §2, §4.1.1 | https://www.rfc-editor.org/rfc/rfc7009.html |
| A3 | Resource Indicators for OAuth 2.0, B. Campbell, J. Bradley, H. Tschofenig, IETF | RFC 8707, Feb 2020 | Standards Track; §§1–2 | https://www.rfc-editor.org/rfc/rfc8707.html |
| B1/E2 | Language-Based Information-Flow Security, Andrei Sabelfeld, Andrew C. Myers | IEEE JSAC 21(1), Jan 2003; DOI 10.1109/JSAC.2002.806121 | Peer-reviewed; §II-C, §IV | https://doi.org/10.1109/JSAC.2002.806121 |
| B2 | Complete, Safe Information Flow with Decentralized Labels, Andrew C. Myers, Barbara Liskov | IEEE S&P, 3–6 May 1998 | Peer-reviewed paper; decentralized labels/declassification | https://www.cs.cornell.edu/andru/papers/sp98/paper.html |
| B3/E1 | Security Policies and Security Models, J. A. Goguen, J. Meseguer | IEEE S&P 1982, pp. 11–20; DOI 10.1109/SP.1982.10014 | Peer-reviewed paper; formal noninterference and stated limits | https://doi.org/10.1109/SP.1982.10014 |
| C1/G1 | Regulation (EU) 2016/679, European Parliament and Council | 27 Apr 2016; OJ L119, 4 May 2016 | EU Regulation; Articles 5, 17, 19 | https://eur-lex.europa.eu/eli/reg/2016/679/oj/eng |
| C2 | The right to erasure (Articles 17 & 19 of the GDPR), Data Protection Commission (Ireland) | Official guidance; page date not stated | Regulator guidance; recipients/erasure | https://www.dataprotection.ie/en/individuals/know-your-rights/right-erasure-articles-17-19-gdpr |
| C3 | Right to erasure, Information Commissioner's Office (UK) | Living guidance; page date not stated; under review after 2025 Act | Regulator guidance; backup systems/beyond use | https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/individual-rights/individual-rights/right-to-erasure/ |
| C4 | Amazon S3 User Guide: Delete object versions; Replication; Versioning workflows, AWS | Living docs; stable revision not stated | Official product documentation; delete markers, replicas, versions | https://docs.aws.amazon.com/AmazonS3/latest/userguide/DeletingObjectVersions.html ; https://docs.aws.amazon.com/AmazonS3/latest/userguide/replication-what-is-isnot-replicated.html ; https://docs.aws.amazon.com/AmazonS3/latest/userguide/versioning-workflows.html |
| D1 | PostgreSQL 19 Documentation — Transaction Isolation, PostgreSQL Global Development Group | PostgreSQL 19; release noted 19 Nov 2026 | Official docs; §13.2.3 | https://www.postgresql.org/docs/19/transaction-iso.html |
| D2 | Transactional outbox pattern, AWS Prescriptive Guidance | Living guidance; page date not stated | Official architecture guidance; atomic outbox, duplicate delivery | https://docs.aws.amazon.com/prescriptive-guidance/latest/cloud-design-patterns/transactional-outbox.html |
| D3 | HTTP Semantics, R. Fielding, M. Nottingham, J. Reschke (eds.), IETF | RFC 9110 / STD 97, Jun 2022 | Standards Track; §9.2.2 | https://www.rfc-editor.org/rfc/rfc9110.html |
| D4 | The Idempotency-Key HTTP Header Field, J. Jena, S. Dalal, D. Tishkin, IETF HTTPAPI WG | draft-ietf-httpapi-idempotency-key-header-09, 21 Nov 2026; expiry 25 May 2027 | Active Internet-Draft, not RFC; §§2–2.6 | https://datatracker.ietf.org/doc/html/draft-ietf-httpapi-idempotency-key-header-09 |
| D5 | What is Step Functions?, Amazon Web Services | Living docs; page date/version not stated | Official product docs; Standard vs Express workflow semantics | https://docs.aws.amazon.com/step-functions/latest/dg/welcome.html |
| F1 | The Algorithmic Foundations of Differential Privacy, Cynthia Dwork, Aaron Roth | FnT TCS 9(3–4), 11 Aug 2014, pp. 211–487; DOI 10.1561/0400000042 | Peer-reviewed; ch. 3.5 composition | https://doi.org/10.1561/0400000042 |
| F2 | Guidelines for Evaluating Differential Privacy Guarantees, Joseph Near, David Darais, Naomi Lefkovitz, Gary Howarth, NIST | NIST SP 800-226, final Mar 2025; DOI 10.6028/NIST.SP.800-226 | NIST Special Publication; composition and implementation hazards | https://doi.org/10.6028/NIST.SP.800-226 |
| G2 | eXtensible Access Control Markup Language (XACML) Version 3.0, OASIS | OASIS Standard, 22 Jan 2013 | Standard; §3.3, §5.48, §7.18 | https://docs.oasis-open.org/xacml/3.0/xacml-3.0-core-spec-os-en.html |
| G3 | ODRL Information Model 2.2, W3C | W3C Recommendation, 15 Feb 2018 | W3C Recommendation; Rules, Assets, Parties, Constraints | https://www.w3.org/TR/odrl-model/ |
| G4 | PROV-O: The PROV Ontology, W3C | W3C Recommendation, 30 Apr 2013 | W3C Recommendation; provenance entity/activity/agent | https://www.w3.org/TR/prov-o/ |
| H1 | Problem Details for HTTP APIs, M. Nottingham, E. Wilde, S. Dalal, IETF | RFC 9457, Jul 2023 | Standards Track; §§3–5 | https://www.rfc-editor.org/rfc/rfc9457.html |
| H3 | CWE-208: Observable Timing Discrepancy, MITRE CWE Content Team | CWE 5.0; entry updated 28 Oct 2026 | Official weakness taxonomy; timing side channel | https://cwe.mitre.org/data/definitions/208.html |
| I1 | Parallel Change, Danilo Sato, MartinFowler.com | 13 May 2014 | Published engineering pattern; expand/migrate/contract | https://martinfowler.com/bliki/ParallelChange.html |
| I2 | PostgreSQL 19 Documentation — Row Security Policies, PostgreSQL Global Development Group | PostgreSQL 19; docs current 2026-11-23 | Official docs; §5.10 and bypass exceptions | https://www.postgresql.org/docs/19/ddl-rowsecurity.html |

## 7. Исследовательские пробелы

1. Ни один рассмотренный стандарт не определяет универсальную cross-domain monotonic revocation frontier для Amai (A).
2. IFC-работы дают модели flow/declassification, но не доказывают полноту Amai sink registry и передачи labels через все derived representations (B).
3. GDPR, backup guidance и object-versioning docs не доказывают, что все внутренние и recipient copies перечислены без project-owned producer/copy inventory (C).
4. RFC 9110, HTTPAPI draft, transaction/outbox и workflow-orchestrator guarantees имеют разные scopes. Ни один не даёт generic exactly-once для любого autonomous receiver; NO_SUBMIT_PROOF должен быть определён на конкретной границе Amai (D).
5. Noninterference определяется относительно observer model и channels; закрытость O38 нельзя вывести только из научной ссылки или пары black-box runs (E).
6. DP composition требует конкретной privacy mechanism/accounting model; numeric limits и допустимый risk остаются решением Amai, не NIST/Dwork–Roth (F).
7. GDPR purpose limitation, XACML obligations, ODRL policy и PROV lineage не устанавливают Amai field taxonomy и permit enforcement (G).
8. RFC 9457 и CWE-208 не доказывают non-disclosure всего error surface без Amai response matrix и paired-channel tests (H).
9. Ни один внешний source не подтверждает полноту Amai writer paths. Writer ownership, code/DB/queue/config inventory и runtime negative evidence должны быть собраны на точной версии продукта (I).

## 8. Итоговая оценка

Исследование даёт первоисточники и предлагаемые contract clauses для всех A–I. Главные риски связаны с полнотой enforcement surface: freshness перед effect, taint propagation, предотвращение повторного появления удалённых копий, неопределённый результат внешнего submit, закрытая observer model, composition telemetry disclosures, field-level purpose binding, error/fallback side channels и неучтённые legacy writers.

Это **не** техническое принятие R2, не проверка реализации, не формальное доказательство и не закрытие замечаний. Proposed clauses и schedules остаются research input до отдельного решения главного архитектора, внесения в owner-approved contract и последующей проверки точной принятой ревизии. H2 resource/SRE review и H3 formal review находятся вне объёма этой работы.
