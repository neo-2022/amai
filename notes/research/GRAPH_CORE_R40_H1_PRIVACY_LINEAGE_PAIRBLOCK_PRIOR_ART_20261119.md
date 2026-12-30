# R4.0 H1 — prior-art: privacy lineage, group merge/split, PairBlockId и first-read authority

**Task ID:** AMAI-20261119-bc17f06a  
**Дата исследования:** 2026-11-19  
**Роль:** H1 — безопасность и приватность  
**Статус:** RESEARCH INPUT ONLY — не архитектурное решение, не implementation authorization и не утверждение текущего состояния Amai.  
**Единственный выход:** notes/research/GRAPH_CORE_R40_H1_PRIVACY_LINEAGE_PAIRBLOCK_PRIOR_ART_20261119.md

## 1. Границы и метод

Исследование охватывает пять назначенных областей:

1. детерминированный cumulative privacy accounting при нескольких родительских линиях и частично пересекающихся защищённых данных;
2. версионирование PrivacySubjectGroup/coalition при merge/split, а также alias, delegation и service-account continuity;
3. неизменяемый PairBlockId и exactly-once логический эффект pair-seal/dedup/sample-count при duplicate, lost ACK и replay;
4. актуальность ACL/policy/disclosure при первом защищённом чтении;
5. полнота реестра участников телеметрии и authority, позволяющая назвать этот реестр полным.

Использованы нормативные публикации IETF, официальная документация Google, Apache Kafka, AWS, NIST, OpenTelemetry и OpenFGA, исследовательские работы, а также первичные GitHub PR/issue. Статусы GitHub указаны по состоянию на дату исследования; открытый PR/issue не считается принятым стандартом или гарантией продукта. Сниппет поиска не использовался как доказательство — значимые источники открыты на странице или через GitHub API-интерфейс.

**Запреты соблюдены:** исходный код Amai, внутренняя БД, SQL, R3.9, зеркала и peer reports не открывались. Поэтому локальная реализация каждого механизма в Amai имеет статус **UNKNOWN / NOT INSPECTED**. Ниже не утверждается, что какой-либо из предлагаемых механизмов уже реализован.

## 2. Краткое резюме

### 2.1. Пять выводов

- **Privacy accounting:** стоимость следует относить к фактической privacy unit и уникальному механизму/исполнению. Две родительские ссылки на одну и ту же выполненную операцию не должны автоматически удваивать её стоимость; две различные операции над одним privacy unit, даже пришедшие по разным lineage, нельзя объявлять независимыми и объединять через parallel composition. Для formal DP нужен явный adjacency relation и доказуемо DP mechanism. Эмпирический O38 disclosure ledger не является автоматически DP accountant.
- **Group lifecycle:** identity группы и membership revision — разные сущности. Merge/split создаёт новые неизменяемые версии и явные predecessor/successor relations. SCIM и OIDC дают полезные правила идентификаторов и доставки изменений, но не задают семантику Amai coalition authorization.
- **PairBlockId:** exactly-once — свойство атомарно зафиксированного бизнес-эффекта, а не доставки сообщения. Kafka транзакции покрывают внутренний Kafka read-process-write путь; для внешней БД нужна её кооперация. Пятиминутный SQS FIFO dedup interval не заменяет долговременный idempotency ledger.
- **First protected read:** TTL-кеш или обычное чтение ACL не дают гарантии, что отзыв или изменение политики уже виден. Нужен причинный freshness floor / revision fence; при невозможности доказать достаточную свежесть чтение должно быть закрыто до повторной проверки.
- **Telemetry registry:** service.instance.id — идентификатор наблюдаемого экземпляра, но не доказательство полноты множества участников. Полноту можно утверждать только при наличии независимого source-of-truth roster, определения scope, watermark/coverage и процедуры reconciliation.

### 2.2. Карта решений для архитекторского рассмотрения

| Контур | Prior-art вывод | Предварительная оценка для Amai |
|---|---|---|
| Multi-parent privacy accounting | Считать distinct executions по фактическим privacy units; не применять parallel composition к пересекающимся единицам | ADAPT |
| Formal DP | RDP/PLD/moments accountant применимы только к описанным DP mechanisms и выбранному adjacency relation | MONITOR / UNKNOWN до формализации O38 и privacy unit |
| Group IDs | Стабильный non-reassignable principal/group ID; отдельные immutable membership revisions и merge/split lineage | ADAPT |
| OIDC subject mapping | Pairwise sub различается между Sector Identifiers; нельзя связывать только по строке sub | ADOPT как внешнее ограничение интеграции |
| SCIM lifecycle | Использовать stable resource IDs, atomic PATCH и асинхронные security events как интеграционные примитивы | ADAPT; SCIM не является ACL policy engine |
| PairBlock replay | Durable idempotency key + атомарная запись эффекта и dedup evidence | ADAPT |
| Kafka/SQS broker dedup | Полезный транспортный барьер, но не достаточная бизнес-гарантия | MONITOR, не принимать как единственную защиту |
| First-read ACL | Revision-aware causal read; cache bypass — только если backend тоже обеспечивает нужную свежесть | ADAPT |
| Telemetry identity | Стабильная identity для каждого наблюдаемого service instance; origin и relay identity не смешивать | ADAPT |
| Registry completeness | Отдельный roster authority + reconciliation и coverage watermark | ADAPT; NIST CM-8 — аналог контроля инвентаризации, не стандарт телеметрии |

## 3. Источники и проверенные свойства

### 3.1. Privacy accounting и композиция

| Источник | Тип / версия / дата / статус | Что подтверждает | Чего не подтверждает |
|---|---|---|---|
| Mironov, “Rényi Differential Privacy”, CSF 2017, pp. 263–275 — https://research.google/pubs/r%C3%A9nyi-differential-privacy/ | Исследовательская работа, 2017 | RDP — определение/аналитический инструмент, позволяющий компактно представлять privacy-loss tail и точнее анализировать композицию разнородных DP mechanisms | Не превращает произвольный disclosure counter в DP; не задаёт Amai privacy unit и не даёт значения бюджета |
| Abadi et al., “Deep Learning with Differential Privacy”, ACM CCS 2016 — https://research.google/pubs/deep-learning-with-differential-privacy/ | Исследовательская работа, 2016 | Moments accountant используется для анализа композиции DP-механизмов при обучении | Не является универсальным счётчиком любых раскрытий; гарантии привязаны к механизмам и параметрам анализа |
| Google dp-accounting 0.6.0, Privacy Accountant — https://dp-accounting.readthedocs.io/en/latest/privacy_accountant.html | Официальная документация библиотеки, версия 0.6.0; текущая опубликованная документация проверена 2026-11-19 | PrivacyAccountant.compose(DpEvent) собирает последовательность событий; PLD обычно точнее до численной погрешности, но медленнее; RDP быстрее, но не всегда tight; не все события поддерживаются каждым accountant; NeighboringRelation фиксируется при инициализации (ADD_OR_REMOVE_ONE, REPLACE_ONE, REPLACE_SPECIAL) | Не выбирает за приложение privacy unit или adjacency relation; не доказывает, что входные события действительно описывают DP mechanism |
| Google Differential Privacy PR #545 — https://github.com/google/differential-privacy/pull/545 | GitHub maintainer PR; создан 2026-10-20, merged 2026-10-28; closed/merged | Исправлен пропуск ошибки вложенного unsupported event в PLD Poisson accounting: раньше supports()/compose() могли принять некорректное вложенное событие, включая пример, возвращавший epsilon=0. Исправление возвращает исходную CompositionError до изменения ledger/accounting state; PR указывает 24 regression tests и 377 тестов в затронутых модулях. PR отдельно отмечает, что опубликованная версия 0.6.0 уже отклоняла исходный пример, а регрессия была на unpublished main | Не доказывает отсутствие иных ошибок DP accountant; не означает, что любая версия из ветки main обладает гарантиями опубликованного релиза |
| Ebadi, Antignac, Sands, “Sampling and Partitioning for Differential Privacy” — https://www.cse.chalmers.se/~dave/papers/sampling2016.pdf | Исследовательская работа, 2016 | Parallel composition при корректном разделении данных может иметь меньшую privacy cost, чем последовательное применение механизмов | Не позволяет применять parallel composition к частично пересекающимся lineage или группам без доказательства непересечения на выбранной privacy unit |

**Ключевая семантика.** В формальной DP сначала задают соседство баз данных (какая одна privacy unit может измениться), затем доказывают DP каждого механизма и применяют корректную композицию. Для фиксированного adjacency relation последовательные механизмы над одной единицей композиционно накапливают стоимость. Parallel composition допустима только при фактическом непересечении участвующих privacy units. Если lineage A и lineage B имеют общую privacy unit, нельзя считать их независимыми только потому, что у них разные parent IDs или разные группы.

**Практический вывод для O38.** Не смешивать:
- эмпирические сведения о раскрытиях/просмотрах/экспозиции (operational disclosure accounting);
- formal DP budget (epsilon, delta), который существует только при определённых механизмах, adjacency relation, параметрах и корректном accountant.

O38 может быть важным эмпирическим счётчиком и требовать cumulative accounting, но без отдельного формального доказательства его результат нельзя называть epsilon/delta или differential privacy guarantee.

**Upstream regression lesson.** PR #545 показывает, почему preflight должен полностью проверять вложенные события и neighboring-relation compatibility до изменения accounting state. Некорректное/неподдерживаемое событие не должно давать «нулевую стоимость» и оставлять частично изменённый ledger.

### 3.2. Group identity, merge/split, alias и delegation

| Источник | Тип / версия / дата / статус | Что подтверждает | Чего не подтверждает |
|---|---|---|---|
| RFC 7643, SCIM Core Schema — https://www.rfc-editor.org/rfc/rfc7643.html | IETF Standards Track, Sep 2015; обновлён RFC 9865 и RFC 9967 | SCIM resource id выдаётся service provider, обязателен, стабилен и не может быть переиспользован для другого ресурса; Group members ссылаются на ресурсы. Это нормативная основа для стабильного resource identity | SCIM не определяет, кто семантически владеет coalition, как merge/split влияет на privacy lineage или какие права получает член |
| RFC 7644, SCIM Protocol — https://www.rfc-editor.org/rfc/rfc7644.html | IETF Standards Track, Sep 2015; обновлён RFC 9865 и RFC 9967 | PATCH-операции применяются последовательно к одному ресурсу; весь PATCH request атомарен: при ошибке исходный ресурс восстанавливается | Не определяет межсервисную транзакцию между несколькими провайдерами и не задаёт application-specific authorization semantics |
| RFC 9865, SCIM Cursor-Based Pagination — https://www.rfc-editor.org/rfc/rfc9865.html | IETF Standards Track, Oct 2025; updates RFC 7643/7644 | Добавляет cursor pagination и соответствующие атрибуты для SCIM providers; полезен для обхода больших roster без принудительного преобразования к offset pagination | Cursor pagination сама по себе не обеспечивает snapshot consistency или completeness без правил поставщика, устойчивого курсора и контроля watermark/expiry |
| RFC 9967, SCIM Profile for Security Event Tokens — https://www.rfc-editor.org/rfc/rfc9967.html | IETF Standards Track, May 2026; updates RFC 7643/7644 | Определяет профиль SCIM security events через SET для асинхронного обмена между provider и receiver, добавляет атрибуты ServiceProviderConfig и возможность асинхронного SCIM request | Это транспорт изменения/события, а не готовая модель групповой авторизации; события могут требовать повторной доставки, cursor/watermark reconciliation и обработки пропусков |
| OpenID Connect Core 1.0, errata set 2, §8.1 — https://openid.net/specs/openid-connect-core-1_0.html | Final specification, актуальная страница с errata set 2; просмотрена 2026-11-19 | Pairwise Subject Identifier должен быть уникальным для каждого Sector Identifier, непереводимым обратно посторонней стороной и детерминированным. Следовательно, один человек может иметь разные sub в разных секторах | Нельзя считать строку sub глобальной или связывать разные pairwise subjects без разрешённого linking mechanism |
| RFC 6749, OAuth 2.0 — https://www.rfc-editor.org/rfc/rfc6749.html | IETF Standards Track, Oct 2012 | Client Credentials Grant предназначен для client acting on its own behalf или доступа по заранее согласованным полномочиям; service client может выступать самостоятельным principal | Не делает service identity человеком и не означает, что действия service account должны приписываться его operator |
| RFC 9700, OAuth 2.0 Security BCP — https://www.rfc-editor.org/rfc/rfc9700.html | IETF Best Current Practice, Jan 2025 | Актуальные рекомендации безопасности для OAuth 2.0 deployments и flows | Не заменяет отдельную семантику actor/effective-subject, delegation grant и group lifecycle в приложении |

**Рекомендованный вариант адаптации.**

- Стабильный идентификатор principal и стабильный идентификатор PrivacySubjectGroup не меняются при переименовании, изменении состава или merge/split.
- Membership snapshot получает собственную монотонную revision/incarnation и immutable content. Изменение набора members создаёт новую версию, а не переписывает исторический snapshot.
- Merge создаёт новую group identity и явные ссылки на обе predecessor identities/revisions. Split создаёт отдельные successor identities и явные ссылки на исходную identity/revision и правило распределения.
- Alias — отдельное отношение с областью действия, временем начала/окончания и источником полномочия; alias не сливает автоматически две principals и не меняет исторические записи.
- Delegation хранит как минимум actor, effective subject, grant identity, scope, validity interval, issuer и revocation/currentness status. Делегирование не стирает исходного субъекта.
- Service account — самостоятельный non-human principal с lifecycle и владельцем/оператором как отдельной связью. Нельзя автоматически считать все действия service account личными действиями владельца.
- Внешний OIDC subject хранится в пространстве issuer + sector/tenant/client context. Pairwise subjects нельзя объединять по совпадению имени, email или визуальному display label без отдельного доказуемого linking authority.

### 3.3. PairBlockId, exactly-once и replay

| Источник | Тип / версия / дата / статус | Что подтверждает | Чего не подтверждает |
|---|---|---|---|
| Apache Kafka 4.4 Design, Message Delivery Semantics — https://kafka.apache.org/44/design/design/ | Официальная документация Apache Kafka 4.4; проверена 2026-11-19 | Idempotent producer использует producer ID + sequence numbers для отбрасывания повторных записей в Kafka log. Для Kafka-to-Kafka read/process/write можно атомарно записать output и consumer offset в транзакции. Exactly-once для внешнего destination требует cooperation самого destination; по умолчанию Kafka гарантирует at-least-once | Idempotent producer не гарантирует exactly-once произвольного внешнего DB side effect; транспортная дедупликация не заменяет бизнесовую дедупликацию |
| AWS SQS FIFO, Exactly-once processing — https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/FIFO-queues-exactly-once-processing.html | Официальная AWS developer documentation; проверена 2026-11-19 | Повторный SendMessage с тем же deduplication ID не создаёт дубликат в пределах 5-минутного deduplication interval; content-based ID строится SHA-256 от body, не message attributes | Пятиминутное окно не является долговременным exactly-once ledger. Хеш тела не различает две независимые идентичные операции и не связывает изменившийся payload с прежним logical event |
| AWS SQS FIFO message identifiers — https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/sqs-fifo-queue-message-identifiers.html | Официальная AWS документация; проверена 2026-11-19 | Message deduplication ID и MessageGroupId — разные concepts; FIFO обеспечивает последовательную обработку внутри MessageGroupId. Receipt handle относится к получению сообщения, а не является стабильным idempotency identity события | Receipt handle нельзя использовать в качестве долговременного PairBlockId |
| Transactional Outbox — https://microservices.io/patterns/data/transactional-outbox.html | Публичный practitioner pattern, текущая страница просмотрена 2026-11-19 | Бизнесовое изменение и outbox record фиксируются в одной DB-транзакции; relay может повторно опубликовать запись после crash между publish и marking-as-sent | Сам outbox не устраняет duplicate delivery у consumer; необходима идемпотентность downstream effect |
| Idempotent Consumer — https://microservices.io/patterns/communication-style/idempotent-consumer.html | Публичный practitioner pattern, текущая страница просмотрена 2026-11-19 | Consumer хранит обработанные message IDs, например через уникальный ключ (subscriberId, messageId), в той же транзакции, что и бизнес-изменение; duplicate становится no-op | Нельзя полагаться на отдельную запись dedup, неатомарную с бизнес-эффектом |
| Apache Kafka PR #2735, KAFKA-4817 — https://github.com/apache/kafka/pull/2735 | Исторический GitHub PR, создан 2017-03-24; closed, not merged; обсуждался до 2020-01-25 | Историческое обсуждение KIP-98 прямо описывает предел idempotent producer при non-recoverable error: без application-level logic могут потеряться гарантии порядка и idempotence; предложен stop producer и проверка log tail | PR не merged и не является источником текущей Kafka 4.4 гарантии; использовать только как историческое предупреждение, а не утверждение о текущей реализации |
| OpenFGA PR #3213 — https://github.com/openfga/openfga/pull/3213 | GitHub PR, открыт 2026-07-18, обновлён 2026-11-04; на дату проверки open/not merged | Описана first-insert race при READ COMMITTED: SELECT FOR UPDATE не может заблокировать ещё не существующую строку; конкурирующие операции проходят precheck, одна выигрывает unique insert, остальные получают конфликт. Предложен bounded retry, есть tests и подтверждение на PostgreSQL | PR открыт; его предложенное исправление нельзя считать релизной гарантией. Пример показывает, что precheck без unique constraint/atomic conflict handling недостаточен |
| OpenFGA PR #3309 — https://github.com/openfga/openfga/pull/3309 | GitHub PR, открыт 2026-09-15, обновлён 2026-11-07; draft/unreviewed по комментариям PR на дату проверки | Описывает concurrent cache-miss amplification: параллельные одинаковые reads приходили до наполнения iterator cache и многократно обращались к datastore; авторы предложили leader/follower inflight coalescing. В комментариях описан реальный production fan-out | Это не exactly-once business effect и не merged guarantee; полезно лишь как пример гонки между параллельными исполнениями |

**Смысл exactly-once.** Для PairBlock требуется exactly-once логический эффект (seal, dedup decision, sample-count increment), а не exactly-once transport delivery. Никакой брокерный флаг не может сам по себе доказать, что запись в другой базе, sample count и checkpoint атомарны относительно повтора.

**Рекомендуемая модель для рассмотрения.**

- PairBlockId — immutable identity конкретного logical pair block / operation intent, не функция mutable group revision, retry counter, broker receipt handle или изменяемого payload.
- Отдельно хранить source operation/execution identity, pair membership/context revision, payload/content digest и delivery attempt. Эти поля описывают контекст и доставку, но не заменяют PairBlockId.
- Durable idempotency ledger должен иметь уникальное ограничение по согласованной области PairBlockId. Первая фиксация создаёт authoritative effect result; последующие повторы читают и возвращают этот результат как no-op.
- Запись first-seen/dedup marker, pair-seal, sample-count increment и соответствующего durable outbox/effect marker должна быть атомарной в одном transactional boundary либо через явно доказанный transactional handoff. Если это разные системы — требуется отдельный protocol/consumer idempotency и reconciliation.
- Merge/split меняет context revision, но не переписывает identity ранее выполненного PairBlock. Повтор той же операции после merge/split должен находить прежний ledger record.
- Считать retry, re-delivery и reprocessing разными понятиями. Re-delivery существующего event ID — тот же эффект; новая независимая операция с тем же содержимым — новый эффект и новая execution identity.

### 3.3.1. Контрпримеры replay и merge/split

**Контрпример A — ACK потерян после commit.**

1. Consumer принимает PairBlockId P.
2. Одна транзакция записывает seal и увеличивает sample count.
3. Транзакция commit проходит, но ACK теряется.
4. Producer повторяет P.
5. Если система полагается только на 5-минутное broker dedup, TTL-cache или receipt handle, после окна повтор снова попадёт в consumer и увеличит sample count второй раз.

**Требуемый инвариант:** повтор P возвращает ранее зафиксированный outcome; effect count не увеличивается.

**Контрпример B — Outbox relay публикует и падает до отметки sent.**

1. Бизнесовая транзакция фиксирует outbox event P.
2. Relay публикует P в брокер.
3. Relay падает до сохранения статуса published.
4. После restart relay публикует P повторно.
5. Без consumer-side durable idempotency marker эффект выполняется второй раз.

**Требуемый инвариант:** consumer marker и business effect атомарны; повторная доставка не меняет состояние.

**Контрпример C — PairBlockId ошибочно включает group-map revision.**

1. Операция P выполнена в group revision G1.
2. Данные групп объединены, создана revision G2.
3. Retry той же операции строит новый ID из pair + G2 и получает P2.
4. Ledger считает P2 новой операцией, хотя это повтор прежнего исполнения.
5. После split одна логическая операция может быть повторно учтена в обоих successor contexts.

**Требуемый инвариант:** GroupRevision — контекст исполнения, но не основание менять identity уже существующей операции.

**Контрпример D — одинаковый payload не равен той же операции.**

1. Два независимых запроса имеют полностью одинаковые параметры и payload hash.
2. Первый PairBlock — P1, второй — P2, с разными execution identities.
3. Если dedup key равен только payload hash, второй независимый запрос подавляется.
4. Если retry первого запроса получает новый payload из-за сериализации/metadata, payload hash может, наоборот, не распознать повтор.

**Требуемый инвариант:** dedup строится на immutable logical operation ID, а content hash используется для проверки integrity/conflict, не как единственная identity.

### 3.4. ACL/policy/disclosure freshness при первом защищённом чтении

| Источник | Тип / версия / дата / статус | Что подтверждает | Чего не подтверждает |
|---|---|---|---|
| Pang et al., “Zanzibar: Google’s Consistent, Global Authorization System”, USENIX ATC 2019 — https://research.google/pubs/zanzibar-googles-consistent-global-authorization-system/ | Исследовательская публикация и описание deployed authorization service, 2019 | Zanzibar уважает causal ordering пользовательских ACL actions относительно authorization checks; описывает external consistency. Это прямой prior art для защиты от “new enemy” и чтения после недавнего revoke | Не доказывает, что произвольный локальный ACL cache или Amai read path имеют такую же гарантию |
| OpenFGA, Query Consistency Options — https://openfga.dev/blog/query-consistency-options-announcement | Официальный engineering/product announcement, 2024-07-30; функция доступна с OpenFGA v1.5.7 | HIGHER_CONSISTENCY может обойти cache и читать непосредственно из DB, тогда как MINIMIZE_LATENCY может использовать cache. Автор прямо предупреждает, что eventual-consistent multi-region adapter может сохранять replication lag даже при bypass cache | Cache bypass не гарантирует linearizable/causally fresh read, если сама DB/read replica отстаёт; продукт не обещает полную свежесть без соответствующей backend гарантий |
| OpenFGA PR #3309 — https://github.com/openfga/openfga/pull/3309 | Open GitHub PR, 2026-09-15; на дату проверки open | В изменениях прямо сохранено поведение, что HIGHER_CONSISTENCY reads bypass cache and coalescing; показывает, что cache semantics должны различаться по consistency class | Открытый PR не изменяет гарантию API и не доказывает свежесть при eventual replication |

**Рекомендованный принцип.** Перед выдачей защищённых bytes первый read должен удостоверить, что решение принято на ACL/policy/disclosure/group revision, не старее причинного floor запроса или последнего подтверждённого изменения. Архитектура может выбрать revision token, causal consistency token, zookie-подобную границу или иной протокол, но название механизма не является гарантией: важна доказуемая семантика сравнения и backend read path.

Если система не может доказать достаточную свежесть из-за недоступности policy service, устаревшей реплики, неизвестной revision или expired token, безопасный исход — не выдавать защищённые данные, а не возвращать прежний cached allow. После обновления авторизации запрос может быть повторён по новой revision.

### 3.5. Telemetry participant registry completeness

| Источник | Тип / версия / дата / статус | Что подтверждает | Чего не подтверждает |
|---|---|---|---|
| FedRAMP 2026 Rev5 Control Guidance, NIST SP 800-53 Rev.5.2.0, CM-8 — https://www.fedramp.gov/2026/reference/rev5-control-guidance/ | Официальная FedRAMP guidance page; каталог NIST 5.2.0, last modified 2026-05-11 | CM-8 требует inventory, которое accurately reflects system, includes all components, avoids duplicate accounting, имеет нужную granularity и accountability data; дальнейшие элементы требуют currency/completeness/accuracy | CM-8 — контроль inventory system components, а не стандарт реестра telemetry participants. Его можно использовать как контрольную аналогию, но не объявлять прямым телеметрическим нормативом |
| OpenTelemetry Service Semantic Conventions — https://opentelemetry.io/docs/specs/semconv/resource/service/ | Официальная спецификация OpenTelemetry, Service Instance status Stable; просмотрена 2026-11-19 | service.instance.id MUST быть уникален для каждой instance одного service.namespace,service.name; opaque UUID рекомендован; Collector не должен назначать instance ID, если он неоднозначно не знает источник telemetry | Одно наблюдаемое service instance не равно полному множеству участников проекта/tenant/team. Наличие стабильного ID не доказывает, что все expected participants зарегистрированы и телеметрируются |
| OpenTelemetry Semantic Conventions issue #4024 — https://github.com/open-telemetry/semantic-conventions/issues/4024 | GitHub issue, создан 2026-08-20, обновлён 2026-10-05; открыт на дату проверки; community/maintainer discussion с production experience report | Автор описывает production relay failure: relay overwrote origin host identity либо origin оставался без relay identity, из-за чего исчезновение одного relay могло выглядеть как исчезновение сотен хостов. Предложенная в issue схема отделяет origin identity от relay host/instance identity и эмитит атрибуты атомарным набором; report говорит о deployment с July 2026 | Issue открыт и не является принятой semantic convention. Это опыт одного deployment, не normative guarantee и не полная registry model |
| OpenTelemetry Semantic Conventions issue #4271 — https://github.com/open-telemetry/semantic-conventions/issues/4271 | GitHub issue, создан 2026-10-29, обновлён 2026-11-07; открыт на дату проверки | Демонстрирует обсуждение различных identity/revision levels для service vs FaaS; одинаковые platform/service fields могут дублироваться или означать разные lifecycle dimensions | Это открытая дискуссия, а не завершённое решение стандарта |

**Рекомендованный принцип.**

- Expected participant set должен поступать от отдельного authority (например, versioned project/tenant/team roster), а не выводиться только из telemetry, которая уже поступила.
- Реестр разделяет expected, observed, unregistered, retired, telemetry-missing, duplicate и unknown состояния.
- Для completeness необходимы scope, roster revision, source-of-truth timestamp, ingestion watermark, producer/relay identity и известные blind spots.
- Отсутствие telemetry не является доказательством отсутствия участника. Участник может быть временно недоступен, отключён от экспорта, скрыт relay outage или находиться вне покрытия receiver.
- Неизвестный observed principal не должен автоматически становиться trusted/registered. Он должен попадать в quarantine/reconciliation path.
- Origin identity и relay identity не должны затирать друг друга. Issue #4024 показывает, что потеря relay identity затрудняет корректное определение liveness/coverage.
- Если хотя бы одна required identity dimension отсутствует или неоднозначна, completeness claim должен быть UNKNOWN/INCOMPLETE, а не COMPLETE.

## 4. Сводные failure schedules и контрольные инварианты

| ID | Failure schedule / предусловие | Риск | Предлагаемый инвариант | Detection | Recovery |
|---|---|---|---|---|---|
| F-PRIV-01 | Два parent lineage частично пересекаются по privacy units; система считает их независимыми partition | Under-count cumulative disclosure/privacy cost | Parallel composition разрешена только при доказанном непересечении выбранных privacy units | Пересечение membership sets / lineage-unit map; reject missing scope | Recompute composed accounting from immutable events with overlap handling; сохранить audit trail |
| F-PRIV-02 | Один mechanism event появляется через два parent links, но был выполнен только один раз | Double-count одной операции или, при неправильном dedup, under-count двух разных операций | Уникальная identity invocation отделена от lineage references | Unique invocation ID; integrity check payload/metadata | Collapse repeated references к одной invocation; distinct invocation IDs учитываются раздельно |
| F-PRIV-03 | Accountant получает unsupported nested event или neighboring-relation mismatch | Некорректный результат вроде epsilon=0 либо частично обновлённое состояние | Preflight всех nested events до mutation; reject atomic | CompositionError с path к offending subevent; ledger hash before/after | Не менять ledger; quarantined event и диагностическое сообщение |
| F-GROUP-01 | Merge A+B создаёт C; после split C → D+E, но идентификаторы переиспользуются или состав переписывается in-place | Потеря исторической принадлежности, смешение privacy lineage | Immutable group identity и immutable membership revision; explicit predecessor/successor edges | Cycle/overlap checks по effective-time ranges; conflicting successors | Новая revision/identity, append-only merge/split event, reconciliation |
| F-GROUP-02 | Два OIDC pairwise sub из разных Sector Identifiers совпадают по display attributes, но не имеют linking authority | False identity merge, cross-tenant deanonymization | Subject namespace включает issuer и sector context; cross-sector linking только по явному разрешению | Duplicate-link detection / issuer-sector mismatch | Reject implicit linking; require authorized linking event |
| F-GROUP-03 | Human user delegates to service account; audit stores only effective subject or only client ID | Потеря actor/effective-subject provenance; confused deputy | Separate actor, effective subject, grant/scope, validity and service principal identities | Missing actor/grant; expired/revoked grant; policy mismatch | Fail closed, revoke/deactivate grant, preserve event history |
| F-PAIR-01 | Consumer commits pair-seal and increments count, ACK lost, same PairBlock redelivered | Duplicate seal/count | Durable PairBlock idempotency key and atomic effect+ledger | Duplicate-ID collision with existing committed outcome | Return previous outcome as no-op |
| F-PAIR-02 | Outbox relay publishes then crashes before marking event sent | Duplicate downstream processing | Consumer marker and business effect atomic; outbox event has immutable operation ID | Outbox resend count + duplicate consumer marker | Retry delivery; duplicate is no-op; reconcile stuck outbox |
| F-PAIR-03 | PairBlockId derives from group-map revision, group is merged/split before retry | Same operation gets new ID, duplicate not recognized | PairBlockId independent of mutable group revision; revision stored as context | Same source operation ID with multiple PairBlockIds | Reject mismatch / map aliases to the original committed PairBlock |
| F-PAIR-04 | Two independent operations have same payload hash | False dedup, legitimate operation suppressed | Payload hash validates integrity only; immutable operation identity controls dedup | Distinct operation IDs same hash; unexpected dedup suppression | Keep both distinct effects; investigate payload-level hash misuse |
| F-ACL-01 | Membership/policy revoked after cached allow; first protected read is served from stale cache | Unauthorized bytes released after revoke | First protected read satisfies minimum ACL/policy/disclosure revision or fails closed | Requested revision vs evaluated revision; cache bypass metrics; stale-read counter | Refresh authoritative policy and retry; no body/metadata leakage on uncertainty |
| F-ACL-02 | Cache bypass reads eventual replica behind writer | False belief that HIGHER_CONSISTENCY is fully fresh | Freshness guarantee documented at full backend layer, not just cache layer | Replica lag/watermark vs required revision | Route to authoritative/strong read or deny until caught up |
| F-TELEM-01 | Relay loses origin ID or overwrites origin with relay ID; relay outage affects many origins | False participant disappearance / false completeness | Keep origin and relay identities distinct; required identity bundle atomic | Origin-vs-relay dimension gaps; fleet-wide correlated gaps | Reconcile via source roster and last-seen watermarks; restore relay path without mass-retiring origins |
| F-TELEM-02 | Roster pagination/cursor truncates or expires, while telemetry ingestion reports only observed subjects | Missing expected participants go undetected | Completeness computed against complete roster snapshot and declared watermark | Expected-vs-observed reconciliation; page cursor expiry/incomplete marker | Restart roster scan from a consistent cursor/revision; mark completeness UNKNOWN until closed |

## 5. Предлагаемые направления ADOPT / ADAPT / MONITOR / REJECT

### ADAPT — рассмотреть как локальные требования

1. **Privacy ledger:** append-only event ledger на immutable invocation identities; parent lineage хранит references, а не собственные независимые копии одного события. Для каждого calculation явным образом задавать privacy unit и neighboring relation. Пересекающиеся privacy units композировать как overlapping/sequential, не parallel.
2. **DP separation:** formal accountant должен иметь отдельную типизированную границу для DP events и не принимать operational disclosure rows как DP evidence без mechanism metadata/proof.
3. **Group lifecycle:** immutable GroupId + immutable MembershipRevision + append-only merge/split/alias/delegation relationships с temporal validity и actor provenance.
4. **PairBlock:** immutable PairBlockId, durable unique constraint, atomic dedup/effect/sample-count record и consumer-side protection для повторной доставки.
5. **First-read authority:** mandatory freshness floor для ACL/policy/disclosure, отдельное измерение для group membership revision; fail closed при неизвестной/недостижимой свежести.
6. **Telemetry closure:** expected roster и observed telemetry reconciled separately; полнота имеет статус и watermark, а не выводится из последнего поступившего span/metric.

### ADOPT — принять как ограничения внешних протоколов

- SCIM resource id нельзя переиспользовать или переписывать для другой сущности.
- OIDC pairwise sub нельзя безусловно сопоставлять между разными Sector Identifiers.
- Kafka exactly-once outside Kafka требует transactional cooperation destination system.
- Отсутствие service.instance.id либо неоднозначный producer identity не должны превращаться в выдуманную identity.

### MONITOR

- RFC 9865 cursor pagination и RFC 9967 async security events: следить за применением конкретных provider, pagination/cursor expiry, event loss/replay и поддержкой сервером.
- OpenFGA HIGHER_CONSISTENCY: использовать как пример consistency preference, но отдельно подтверждать backend/region guarantees.
- OpenTelemetry issues #4024 и #4271: открытые discussion/experience reports, отслеживать, будут ли приняты conventions и как изменится status.
- Открытые OpenFGA PR #3213/#3309: полезные доказательства edge cases, не считать merged/released до повторной проверки статуса.

### REJECT / NOT APPLICABLE

- **Reject:** использовать broker dedup window как единственный PairBlock exactly-once barrier.
- **Reject:** дедуплицировать logical operations только по content hash, group display name, mutable group revision, receipt handle или retry sequence.
- **Reject:** объявлять non-overlapping composition только потому, что parent IDs различаются.
- **Reject:** выводить formal DP guarantee из empirical O38 disclosure count.
- **Reject:** считать telemetry registry complete на основании только observed telemetry; missing telemetry не доказывает отсутствия principal.
- **Reject:** считать cache bypass доказательством causal freshness без подтверждения backend semantics.

### UNKNOWN / требуют локального доказательства

- Реализованы ли в Amai указанные ledgers, stable IDs, causal tokens, ACL fences или roster reconciliation — **UNKNOWN**: исходники и внутренняя БД не инспектировались по условиям задачи.
- Существует ли formal DP mechanism и конкретная privacy unit для O38 — **UNKNOWN** в рамках настоящего исследования; ни бюджет, ни DP claim не выводятся из имеющегося prior art.
- Какой consistency model обеспечивает фактический storage backend Amai — **UNKNOWN**.
- Есть ли у Amai атомарный transaction boundary для pair-seal, sample-count и dedup evidence — **UNKNOWN**.

## 6. Минимальные проверяемые критерии для последующего проектирования

Эти пункты — research-derived candidates for a later design/test plan, не утверждённый DOD и не разрешение на реализацию:

1. Повторная ссылка на одну invocation через два родительских lineage не должна дважды изменять cumulative accounting state.
2. Две разные invocations над одной privacy unit должны оставаться различимыми и не получать parallel-composition shortcut без доказанного disjointness.
3. Unsupported nested privacy event или несовпадающий neighboring relation должен быть отклонён до изменения состояния accountant.
4. Merge и split должны создавать новые revision/identity relations, не переписывая старые membership snapshots.
5. Pairwise subjects разных issuer/sector не могут быть объединены автоматически.
6. Delegation revocation/expiry должна блокировать следующий protected read при freshness check, даже если прежний cache entry содержит allow.
7. PairBlock после committed effect + потерянного ACK не должен увеличивать sample-count при повторе.
8. Crash outbox relay между publish и sent-marker не должен повторно применять downstream effect.
9. Независимые operation IDs с одинаковым payload не должны подавляться друг другом.
10. ACL/policy revision ниже требуемого freshness floor должен привести к deny/no-bytes, а не stale allow.
11. Неизвестный telemetry participant и expected participant без telemetry должны оставаться разными состояниями.
12. Incomplete roster pagination / expired cursor не может завершиться статусом COMPLETE без нового закрытого прохода и watermark.

## 7. Границы доказательств и срок повторной проверки

- Документация Google, IETF, Apache Kafka, AWS, NIST и OpenTelemetry описывает только заявленные ими API/стандарты/гарантии; перенос на Amai требует отдельной проверки модели угроз, transaction boundary и failure domains.
- GitHub PR #545 merged, но его собственное описание различает исправление в unpublished main и поведение released dp-accounting 0.6.0; это различие нельзя опускать.
- GitHub PR #2735 закрыт и не merged; он оставлен как историческое описание предела producer-level idempotence, а не как текущая спецификация Kafka.
- GitHub PR #3213 и #3309 открыты на момент проверки; их содержимое — доказательство обсуждаемой гонки и предложенных исправлений, не доказательство релизного поведения.
- GitHub issue #4024 — production experience report и открытая дискуссия; он не является принятой спецификацией OpenTelemetry.
- RFC 9865 и RFC 9967 обновляют RFC 7643/7644, но не задают Amai-specific group authorization или privacy accounting.
- Внешние ссылки и состояния issues/PR следует перепроверить до решения/implementation freeze, особенно open items и версии библиотек.
- Никаких Amai source/runtime tests, benchmarks, DB checks, security proofs или implementation checks в этом задании не выполнялось.

## 8. Библиография

1. Mironov, I. *Rényi Differential Privacy*. CSF 2017. https://research.google/pubs/r%C3%A9nyi-differential-privacy/
2. Abadi, M. et al. *Deep Learning with Differential Privacy*. ACM CCS 2016. https://research.google/pubs/deep-learning-with-differential-privacy/
3. Google. *dp-accounting 0.6.0 — Privacy Accountant*. https://dp-accounting.readthedocs.io/en/latest/privacy_accountant.html
4. Google Differential Privacy. PR #545, *Fix unsupported subevents in PLD Poisson accounting*. https://github.com/google/differential-privacy/pull/545
5. Ebadi, H.; Antignac, T.; Sands, D. *Sampling and Partitioning for Differential Privacy*. 2016. https://www.cse.chalmers.se/~dave/papers/sampling2016.pdf
6. IETF. RFC 7643, *SCIM Core Schema*. https://www.rfc-editor.org/rfc/rfc7643.html
7. IETF. RFC 7644, *SCIM Protocol*. https://www.rfc-editor.org/rfc/rfc7644.html
8. IETF. RFC 9865, *SCIM Cursor-Based Pagination*. October 2025. https://www.rfc-editor.org/rfc/rfc9865.html
9. IETF. RFC 9967, *SCIM Profile for Security Event Tokens*. May 2026. https://www.rfc-editor.org/rfc/rfc9967.html
10. OpenID Foundation. *OpenID Connect Core 1.0 incorporating errata set 2*, §8.1. https://openid.net/specs/openid-connect-core-1_0.html
11. IETF. RFC 6749, *OAuth 2.0*. https://www.rfc-editor.org/rfc/rfc6749.html
12. IETF. RFC 9700, *OAuth 2.0 Security Best Current Practice*. January 2025. https://www.rfc-editor.org/rfc/rfc9700.html
13. Apache Kafka. *Kafka 4.4 Design — Message Delivery Semantics*. https://kafka.apache.org/44/design/design/
14. AWS. *Exactly-once processing in Amazon SQS FIFO queues*. https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/FIFO-queues-exactly-once-processing.html
15. AWS. *FIFO queue message identifiers*. https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/sqs-fifo-queue-message-identifiers.html
16. Richardson, C. *Transactional Outbox*. https://microservices.io/patterns/data/transactional-outbox.html
17. Richardson, C. *Idempotent Consumer*. https://microservices.io/patterns/communication-style/idempotent-consumer.html
18. Apache Kafka. PR #2735, KAFKA-4817, historical non-merged discussion. https://github.com/apache/kafka/pull/2735
19. OpenFGA. PR #3213, first-insert duplicate race, open at review. https://github.com/openfga/openfga/pull/3213
20. OpenFGA. PR #3309, concurrent identical read coalescing, open/draft at review. https://github.com/openfga/openfga/pull/3309
21. Pang, R. et al. *Zanzibar: Google’s Consistent, Global Authorization System*. USENIX ATC 2019. https://research.google/pubs/zanzibar-googles-consistent-global-authorization-system/
22. OpenFGA. *Query Consistency Options*, 2024-07-30. https://openfga.dev/blog/query-consistency-options-announcement
23. NIST SP 800-53 Rev.5.2.0, CM-8 via FedRAMP 2026 control guidance, catalog last modified 2026-05-11. https://www.fedramp.gov/2026/reference/rev5-control-guidance/
24. OpenTelemetry. *Service Semantic Conventions — Service Instance*. https://opentelemetry.io/docs/specs/semconv/resource/service/
25. OpenTelemetry Semantic Conventions. Issue #4024, relay identity experience report, open; created 2026-08-20, updated 2026-10-05. https://github.com/open-telemetry/semantic-conventions/issues/4024
26. OpenTelemetry Semantic Conventions. Issue #4271, service/FaaS identity discussion, open; created 2026-10-29, updated 2026-11-07. https://github.com/open-telemetry/semantic-conventions/issues/4271

---

**Заключение H1:** prior art supports a design direction centered on immutable identities, explicit revisions, durable idempotency and revision-aware authorization. It does not authorize any implementation change and does not establish that Amai already satisfies these properties. Final ADOPT/ADAPT choices, local invariants and release gates remain with the chief architect.
