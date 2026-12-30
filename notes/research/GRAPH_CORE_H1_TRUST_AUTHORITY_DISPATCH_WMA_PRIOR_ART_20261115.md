# Внешнее исследование: независимые trust roots, удаление данных после PITR, финальная авторизация dispatch и доказательства принятого semantic use

**Задача:** AMAI-20261115-7fb0dee5  
**Роль:** H1 — независимый исполнитель  
**Дата среза исследования:** 15 ноября 2026 г.  
**Тип работы:** external prior-art research only  
**Выходной артефакт:** notes/research/GRAPH_CORE_H1_TRUST_AUTHORITY_DISPATCH_WMA_PRIOR_ART_20261115.md

---

## 1. Итог для архитектора

Исследование первичных спецификаций, RFC, нормативных материалов и upstream-истории подтверждает четыре независимых архитектурных вывода.

1. **Независимый корень доверия нельзя заменить подписью, хранящейся в той же области отказа или восстановления, которую эта подпись должна контролировать.** TUF показывает проверяемую модель цепочки root metadata: двойной threshold старого и нового корней, строго последовательные версии, неоткатываемое локальное сохранение и expiry против freeze. Sigstore описывает публичную церемонию корневого подписания и сменяемый набор пяти keyholders из разных организаций. Но даже эти модели требуют отдельного анализа организационной независимости, восстановления из backup и устойчивости к split-view. Один transparency log не является независимым truth oracle: RFC 9162 относит gossip к активной области исследований, а Rekor v1.4.0 удалил stable checkpoint/witnessing из текущей ветки v1, оставив witnessing как направление Rekor v2. [S01–S07]

2. **PITR может корректно восстановить базу на состояние до удаления.** PostgreSQL прямо документирует восстановление к предыдущей временной точке и образование timeline после recovery. Следовательно, если единственная запись об erasure/restriction находится в той же восстанавливаемой БД, восстановление старой timeline может вернуть эту запись из прошлого состояния. Это DERIVED архитектурный риск, а не обнаруженный дефект Amai. EDPB в отчёте 2026 года приводит конкретный ответ национального DPA о том, что некоторые контролёры не имеют процесса, предотвращающего повторное восстановление ранее удалённых/ограниченных данных после восстановления из неизменённого backup. GDPR устанавливает право на erasure с условиями и исключениями, а также restriction и уведомление recipients; право не является безусловным и не означает, что всякое хранение в backup автоматически незаконно. [S08–S13]

3. **Решение о доступе до помещения события в очередь не является достаточной авторизацией для будущей доставки.** RFC 7009 предупреждает о задержке распространения revocation; RFC 7662 описывает проверку активного состояния токена, но active token не доказывает текущие права на конкретный объект и цель использования. RFC 8707 даёт механизм связывания токена с resource audience, RFC 9396 — перенос fine-grained authorization details, а Zanzibar демонстрирует значение согласованного порядка ACL-изменений и проверок. Вместе эти источники обосновывают проверку текущего principal, recipient, purpose, object/version и policy revision непосредственно у финального recipient-visible side effect. Требование атомарной связи проверки и эффекта — DERIVED архитектурный вывод, который должен быть выражен через транзакцию, CAS/fencing либо проверку одноразового capability на стороне effect sink. [S14–S18]

4. **Provenance, подпись, свежесть и идемпотентность — разные свойства.** W3C PROV-O описывает Agents, Entities, Activities и derivation; in-toto предоставляет формат подписанных typed attestations; CloudEvents даёт стабильную идентичность события через source и id; RFC 9334 показывает nonce-based freshness. Но ни один из этих механизмов сам по себе не доказывает, что конкретный recipient действительно принял семантическое утверждение и применил его в допустимом контексте. В частности, nonce не делает свежим исходный claim, сформированный до nonce. Idempotency-Key draft остаётся Internet-Draft, а не действующим RFC. Поэтому наличие доверенной receipt authority и надёжного evidence accepted semantic use остаётся UNKNOWN. Пока это неизвестно, WMA следует сохранять ephemeral/non-reinforcing: получение, пересылка или чтение memory item не должны сами по себе усиливать её вес. [S19–S24]

### Сводный статус рекомендаций

| Область | Статус prior-art | Вывод |
|---|---|---|
| Root-chain, threshold rotation, anti-rollback, expiry | **ADAPT** | Перенести инварианты TUF, не копировать его recovery-логику без отдельного threat analysis |
| Независимость keyholders и ceremony | **ADAPT** | Разделить организационные и технические домены; число ключей само по себе не гарантирует независимость |
| Transparency log / witnesses | **ADAPT / REJECT as sole authority** | Несколько независимых witnesses и сравнение checkpoints полезны; один лог не является независимым root |
| Rekor v1 stable checkpoint/witnessing | **NOT AVAILABLE in v1.4.0** | Не ссылаться на эту функцию как на действующую гарантию Rekor v1 |
| Erasure после PITR | **ADAPT** | Нужен независимый от PITR authority/ledger и restore quarantine до replay |
| GDPR | **APPLICABLE LEGAL CONSTRAINT** | Erasure, restriction, exceptions и recipient notification должны трактоваться юридически, а не как одно техническое действие |
| Авторизация final dispatch | **ADAPT** | Перепроверять актуальную политику на стороне конечного эффекта |
| Provenance и signed attestations | **ADAPT** | Подписывать typed claims и связывать их с предметом, контекстом и происхождением |
| Semantic-use acceptance receipt | **UNKNOWN** | Authority и критерий принятого использования ещё не установлены |
| WMA durable reinforcement | **BLOCKED BY UNKNOWN AUTHORITY** | До выбора authority сохранять WMA ephemeral/non-reinforcing |

---

## 2. Scope, метод и ограничения

### 2.1. Вопрос исследования

Какие проверенные внешние модели и отказные сценарии полезны при проектировании:

- отдельного trust root / expected-membership authority, устойчивого к rollback и смене ключей;
- политики удаления и restriction, которая не теряется при PostgreSQL PITR;
- актуальной ACL/purpose/recipient проверки на последней границе перед внешним побочным эффектом;
- проверяемого и replay-safe свидетельства того, что получатель принял и использовал семантический факт для разрешённой цели.

### 2.2. Метод

Использованы первичные документы соответствующих владельцев стандартов и upstream-проектов: TUF Specification 1.0.37; RFC 7009, 7662, 8707, 9162, 9334 и 9396; PostgreSQL 18 documentation; GDPR Regulation (EU) 2016/679; EDPB CEF 2025 report и Annex 1; NIST SP 800-88 Rev. 2; W3C PROV-O; официальная документация и GitHub issue/PR/release история Sigstore/Rekor, TUF, in-toto и CloudEvents; paper USENIX ATC 2019 по Zanzibar.

Для каждого существенного утверждения различается:
- **DOCUMENTED_PRIMARY** — прямо написано в первичном стандарте/документе;
- **OBSERVED_UPSTREAM** — подтверждено состоянием upstream release, issue или PR;
- **DERIVED** — логический вывод из документированных механизмов и hostile schedule;
- **HYPOTHESIS** — возможная модель, требующая дальнейшего проектного выбора;
- **UNKNOWN** — факт о реализации Amai или выбранной authority, который в этой задаче не проверялся.

Issue/PR discussion — свидетельство обсуждения и принятого upstream решения в указанных пределах, но не нормативный стандарт и не независимый security audit.

### 2.3. Обязательные границы

Это внешнее исследование, а не аудит реализации Amai. Не читались исходники, схемы, конфигурация, базы данных, runtime и внутренние design artifacts Amai. Не исследовались запрещённые диапазоны Crosswalk R2 D2 (строки 201–386) и производные от них. Не запускались tests, build, DB, network probes, restore, deployment, services или runtime. Не выводится ни наличие, ни отсутствие уязвимости в Amai. Результаты ниже являются prior-art и проектными кандидатами, а не принятыми архитектурными решениями Amai.

---

## 3. Тема A — independent trust roots, expected-membership и anti-rollback

### 3.1. TUF: root rotation как проверяемая цепочка, а не «валидная подпись»

**Источник:** TUF Specification 1.0.37, последняя модификация 8 октября 2026 г. [S01]

Документированный алгоритм обновления root metadata требует, чтобы root версии N+1 имел threshold подписей, заданный в доверенном root N, и отдельно threshold подписей, заданный в новом root N+1. Один key ID не может учитываться более одного раза в threshold. Версия нового root должна быть строго N+1; после проверки root сохраняется в non-volatile storage. Проверка expiry защищает от freeze: expiry trusted root должна быть позже фиксированного времени начала update. Отдельные timestamp/snapshot правила также сравнивают версии и expiry. [S01, §5.3–5.4]

**DOCUMENTED_PRIMARY:** TUF даёт сильный образец перехода от старого trust root к новому: новая конфигурация не может единолично объявить себя доверенной; требуется threshold старого и нового корней.

**DERIVED:** Для ожидаемого состава участников/ключей одной подписи от участника, которого сам проверяемый реестр только что объявил допустимым, недостаточно. Нужен заранее доверенный anchor, независимый от изменяемого membership store, и доказуемая последовательность его обновлений.

**Ограничение применимости:** TUF предназначен для защиты метаданных распространения ПО. Его root chain, metadata roles, expiry и update workflow полезны как паттерн; они не являются готовым протоколом для ACL/Graph Core/WMA. В частности, шаги восстановления после fast-forward нельзя переносить как универсальную схему.

### 3.2. Контрпример: recovery сам может открыть rollback window

Upstream issue [theupdateframework/specification#269](https://github.com/theupdateframework/specification/issues/269) был открыт 22 января 2023 г. и закрыт 26 января 2023 г. со state reason not_planned. Автор описал три опасения относительно fast-forward recovery step 5.3.11: неопределённость критерия key rotation, crash window между сохранением нового root и удалением metadata, а также возможность rollback при некоторых сценариях восстановления. В обсуждении maintainers отметили, что предложенное добавление root_version/ограничения версий создаёт дополнительную сложность для repository administrators и может нарушить сценарии повторного использования metadata между разными репозиториями; предпочтение было отдано исправлению существующих реализаций и прояснению спецификации. [S06]

PR [theupdateframework/specification#150](https://github.com/theupdateframework/specification/pull/150) с названием “Rollback attacks and fast forward recovery” на дату исследования остаётся открытым и не должен выдаваться за merged implementation. Более ранний PR #86 был закрыт без merge в сентябре 2021 г. [S07]

**OBSERVED_UPSTREAM:** даже внутри TUF recovery и key rotation были предметом существенной дискуссии; наличие в стандарте определённых шагов не гарантирует, что их интуитивное толкование или упрощённая реализация будет безопасно.

**DERIVED:** monotonic counter, версия root, revoke/rotate key и удаление локальных metadata нельзя смешивать в один атомарно неразмеченный процесс. Recovery должен иметь собственный crash-consistent state machine и отдельно заданный доверенный high-water mark.

**Рекомендация:** использовать TUF как источник инвариантов (двойной threshold, последовательная версия, persistence, expiry), но не воспроизводить его fast-forward recovery без собственного анализа состояний до/после crash, восстановления backup, multi-root и отзыва ключей.

### 3.3. Sigstore Trust Root: организационное разделение ключей

Официальная Security Model Sigstore описывает Trust Root, сформированный публичной церемонией подписания, и ротацию пяти keyholders из разных компаний и академических организаций; модель использует принципы TUF. [S02]

**DOCUMENTED_PRIMARY:** Trust Root сочетает публичный ceremony, разделение keyholders и роль TUF.

**DERIVED:** «Пять ключей» не означает «пять независимых доменов» автоматически. Независимость требует проверить, кто контролирует устройства, recovery accounts, KMS, CI, учётные записи, администрирование, процедуру ротации и аварийное восстановление. Пять ключей, управляемых одной командой или одним recovery channel, образуют один административный failure domain.

**Рекомендация:** в проектной модели ожидаемого membership authority фиксировать не только key IDs и threshold, но и независимость custodian domains, ключевую эпоху, политику замены/отзыва, root version и доказательство, что эти данные невозможно вернуть в прошлое вместе с основным store.

### 3.4. Transparency logs: inclusion ≠ consistency ≠ independent truth

RFC 9162 (Certificate Transparency v2.0, декабрь 2021, Experimental) описывает Signed Tree Heads и append-only Merkle proofs. RFC прямо отмечает, что нарушения append-only property или ограничений частоты выдачи STH можно обнаруживать, когда несколько клиентов сравнивают свои STH; gossip — активное направление исследований, не определённое самим RFC. [S03]

Архитектурный документ Rekor описывает stable checkpoints и несколько witnesses как возможный способ согласовать один checkpoint между проверяющими. Сам документ unversioned (ветка main) и содержит design/architecture material, а не гарантию присутствия конкретного механизма в любой версии Rekor. [S04]

Upstream-история показывает важную границу реализации:
- Rekor PR #1461 был merged 14 мая 2023 г. и добавил periodic stable checkpoint в Redis с интервалом около пяти минут как подготовку к witnessing/gossip. [S25]
- Issue #2136 о хранении stable checkpoint через MySQL был закрыт как completed в августе 2025 г.; комментарий maintainer при этом отмечал, что механизм будет obsolete с Rekor v2. [S28]
- Rekor PR #2537 удалил stable checkpoint feature; PR был merged 28 июля 2025 г. [S26]
- Changelog Rekor v1.4.0 прямо говорит, что stable checkpoint удалён из Rekor v1 как неиспользуемый; witnessing будет добавлен в предстоящий Rekor v2. [S05]
- Issue #1566 о переходе от Signed Entry Timestamp к обязательным inclusion proofs закрыт после изменения client specs. Maintainer уточнил, что SET остаётся отдельным signed commitment с log index, но не заменяет inclusion proof. [S27]

**OBSERVED_UPSTREAM:** нельзя считать, что Rekor v1.4.0 предоставляет stable checkpoint witnessing, основываясь только на старом PR, в котором эта функция когда-то появилась.

**DERIVED:** подпись log checkpoint доказывает, что конкретный оператор подписал конкретный checkpoint; она не доказывает, что этот оператор не выдаёт конфликтующий checkpoint другой группе клиентов. Merkle inclusion proof доказывает inclusion относительно предъявленного tree head, а не глобальную единственность представления журнала.

**Рекомендация:** transparency log можно рассматривать как дополнительный публичный audit/monitoring слой. Нельзя назначать единственный лог самостоятельным корнем membership/truth. Для split-view защиты нужны независимые witnesses/monitors, согласование checkpoint между независимыми доменами и определённый клиентский алгоритм, который знает, сколько независимых подтверждений требуется и что делать при конфликте.

### 3.5. Кандидатные инварианты trust authority

1. Есть bootstrap anchor, полученный вне контролируемого им store.
2. Root version и key epoch монотонны и защищены от rollback на уровне, не откатываемом тем же PITR.
3. Rotation требует threshold подтверждений старой и новой конфигураций.
4. Ключи принадлежат разным административным/security domains; это отражено в модели угроз, а не выведено из количества ключей.
5. Действия revoke, rotate, expire, recover и restore имеют разные события и правила.
6. Новый root не может понизить доверенный high-water mark.
7. При отсутствии независимого anchor, конфликте root chain или недоступности witness/checkpoint решение — fail closed, а не возврат к последней локальной копии без пометки stale.

**Статус выбора authority для Amai: UNKNOWN.** Исследование не устанавливает, какой компонент проекта должен иметь эту роль.

---

## 4. Тема B — erasure/restriction и PostgreSQL PITR

### 4.1. PITR может восстановить состояние до erasure

PostgreSQL 18 documentation описывает WAL archiving и восстановление базы к заданной временной точке. Документация приводит прямой пример: если критическая таблица была удалена в 17:15, базу можно восстановить на 17:14 предыдущего дня; после recovery возникает новая timeline, чтобы отделить восстановленную ветвь от дальнейшей истории. PostgreSQL 18.7 был выпущен 12 ноября 2026 г.; ссылка ниже ведёт к документации PostgreSQL 18. [S08]

**DOCUMENTED_PRIMARY:** PITR по определению может вернуть базу в прошлое, в котором событие удаления ещё не произошло.

**DERIVED:** если запись об erasure/restriction хранится исключительно внутри той же базы, PITR способен восстановить и удалённый объект, и состояние ledger до соответствующего tombstone. Это не ошибка PostgreSQL: это семантика восстановления базы.

### 4.2. Юридические требования нельзя сводить к «удалять всё немедленно»

Регламент (EU) 2016/679 (GDPR):
- Article 17 устанавливает право на erasure и обязанность контролёра удалять персональные данные без undue delay при наличии одного из предусмотренных оснований. Статья содержит исключения, включая правовые обязанности, определённые задачи общественного интереса, свободу выражения и защиту/осуществление правовых требований. Article 17(2) предусматривает разумные шаги, включая технические меры, для информирования других контролёров при публичном раскрытии данных. [S09]
- Article 18 задаёт restriction of processing в предусмотренных случаях (например, спор о точности, незаконная обработка при возражении против удаления, сохранение для правовых требований, возражение до проверки оснований); в период restriction обработка ограничивается предусмотренными статьёй условиями. [S09]
- Article 19 требует сообщать о rectification, erasure или restriction получателям, которым данные раскрывались, кроме случаев невозможности или несоразмерных усилий. [S09]

**Вывод:** система должна различать legal disposition erase, restrict, retain under exception/legal hold, а не реализовывать один технический флаг deleted для всех случаев.

### 4.3. EDPB: backup restore без повторного применения erasure — реальный практический challenge

18 февраля 2026 г. EDPB опубликовал итоги CEF action по right to erasure. В течение 2025 г. в нём участвовали 32 DPAs; 9 проводили formal investigations/ongoing investigations, 23 — fact-finding; всего ответили 764 контролёра. [S10]

В Annex 1 на стр. 49 в разделе “Technical aspects — Issue 1: Backups” приведён конкретный ответ национального DPA: у некоторых контролёров отсутствуют надлежащие процессы удаления из backup; некоторые не удаляют там персональные данные и не имеют процесса, предотвращающего восстановление ранее restricted/deleted data после восстановления unadjusted backup. Для возврата к требуемому состоянию после restore требуется повторить удаления затронутых документов и персональных данных, документируя этот процесс. [S11, стр. 49]

Это отчёт о конкретных национальных ответах и выявленных вызовах, а не статистическое утверждение, что все или большинство контролёров допускают такой дефект. Он подтверждает, что backup/restore — признанная практическая проблема исполнения erasure.

### 4.4. «Beyond use» и media sanitization — разные уровни

ICO UK GDPR guidance говорит, что если backup невозможно немедленно изменить, контролёр может оставить данные внутри backup до планового overwriting при условии, что backup поставлен beyond use и данные внутри не используются для других целей. Но сама страница прямо сообщает, что из-за изменений Data (Use and Access) Act guidance находится на пересмотре. Это UK-only guidance, а не право ЕС и не замена GDPR analysis. [S12]

NIST SP 800-88 Rev. 2 опубликован 26 сентября 2025 г. и заменил Rev. 1. Документ описывает media sanitization — сделать доступ к данным на носителе практически неосуществимым для заданного уровня усилий, включая программу sanitization и cryptographic erase. Он не является протоколом логического удаления одной строки/объекта из PostgreSQL, реплик, индексов и backup-веток. [S13]

**Рекомендация:** не смешивать:
- logical erasure/restriction record в предметной системе;
- запрет использования backup до предусмотренного schedule;
- уничтожение носителя или ключа шифрования;
- удаление копий, производных, индексов и получательских копий.

### 4.5. Кандидатная модель restore-safe erasure authority

**DERIVED / PROPOSED, не реализовано и не принято в Amai:**

- Вынести monotonic erasure/restriction authority из того же restore domain, что и основное data plane. Authority должна иметь sequence/high-water mark, который не возвращается назад при обычном PITR основной БД.
- Каждая запись должна фиксировать субъект/объект и scope, legal disposition, sequence, timestamp, issuer/authority, policy version, основание и статус уведомления recipients. Сами идентификаторы/хеши могут оставаться персональными данными, если возможна связь с субъектом; hash не равен anonymization.
- Любой restore сначала поднимается в quarantine / not-serving state. До открытия внешнего доступа он должен получить актуальный authority checkpoint, проиграть все события после точки backup и пересчитать/удалить/ограничить данные в live DB, replicas, caches, search/vector projections, object storage и получательских копиях.
- Restore branch, не имеющий подтверждённой непрерывности authority, не должен обслуживать запросы и не должен dispatch-ить ранее восстановленные записи.
- Требуется различать erasure vs restriction vs legal hold/exception; replay должен сохранять основания для retention и не превращать удаление в безусловную purge-политику.
- Уведомление recipients и обработка downstream copies — отдельный durable workflow, а не побочный эффект локального delete.

### 4.6. Hostile schedule: deleted record reappears after PITR

1. В БД в sequence 410 объект существует.
2. На sequence 431 юридически допустимое решение erasure записано в той же БД; объект удалён.
3. Backup был сделан на sequence 420.
4. Оператор восстанавливает БД на backup 420, чтобы исправить другую ошибку.
5. Если система начинает serving сразу, объект с sequence 420 снова существует, а запись erasure 431 отсутствует.
6. Только независимый monotonic authority, replay после backup и quarantine до reconciliation препятствуют этому сценарию.

**Что доказано:** PostgreSQL способен восстановить старое состояние; EDPB приводит практический пример отсутствия restore reconciliation.  
**Что не доказано:** что данный сценарий присутствует в Amai. Локальная проверка запрещена этим поручением.

---

## 5. Тема C — current ACL / purpose / recipient authorization на финальном dispatch

### 5.1. Токен активен — но конкретное действие может быть запрещено

**RFC 7009 — Token Revocation (2013).** После успешной revocation token больше не должен использоваться, однако RFC прямо указывает, что в реальных распределённых системах может существовать propagation delay: часть серверов уже знает об инвалидировании, другая ещё нет. [S14]

**RFC 7662 — Token Introspection (2015).** Introspection позволяет resource server запросить active state токена и связанные сведения. RFC уточняет, что смысл active зависит от информации authorization server; обычно true означает, что токен выпущен данным сервером, не отозван и находится в интервале валидности. Это свойство токена, а не доказательство текущей ACL на объект или разрешённой purpose. [S15]

**DERIVED:** ранее закешированный active response или ещё не распространившаяся revocation не являются достаточным основанием для внешнего dispatch при высоком риске. Ещё важнее: действующий токен сам по себе не решает, может ли получатель получить этот объект в этот момент и для этой цели.

### 5.2. Audience и fine-grained request details

- **RFC 8707 — Resource Indicators (2020):** authorization server SHOULD ограничивать audience выданного access token ресурсом или ресурсами, указанными в resource parameter. Это помогает не использовать токен, предназначенный одному resource server, в другом. RFC не задаёт object-level ACL и semantic purpose. [S17]
- **RFC 9396 — Rich Authorization Requests (2023):** authorization_details несёт fine-grained сведения о запрашиваемом доступе; в примерах присутствуют type, actions, datatypes и resource identifiers. RFC определяет транспортный механизм, но не универсальный vocabulary для всех доменов и не собственную policy engine для конкретного проекта. [S16]

**Рекомендация:** привязывать authorization decision не к одному token scope, а к конкретной комбинации principal, resource/audience, action, object/version, recipient и purpose. Формат purpose должен быть согласован между issuer и verifier; нельзя выводить его из свободного текста без отдельной политики.

### 5.3. Zanzibar: согласованный порядок ACL-изменений

Работа “Zanzibar: Google’s Consistent, Global Authorization System” представлена на USENIX ATC 2019. Она описывает глобальную систему отношений доступа и необходимость внешне согласованной обработки ACL changes и permission checks. Это peer-reviewed systems paper, а не универсальный стандарт dispatch; её полезность здесь — в демонстрации, что корректная проверка доступа зависит от порядка/версии ACL, а не только от локального boolean результата. [S18]

### 5.4. Кандидатный final side-effect fence

**DERIVED / PROPOSED:**

Непосредственно перед внешним эффектом (получательская доставка, раскрытие, запись в downstream store или иной необратимый эффект) должна быть доступна проверка актуального контекста:

- authenticated principal / executing agent;
- recipient identity и tenant/project;
- конкретный object/claim и его current version/digest;
- action;
- explicitly authorized purpose и связанная task/contract;
- policy/ACL revision либо эквивалентный consistency token;
- expiry, revocation, consent/restriction/erasure state;
- resource audience / capability scope;
- destination binding, чтобы route/alias нельзя было незаметно заменить после первоначальной проверки.

**TOCTOU invariant:** между успешной проверкой и побочным эффектом состояние, на котором основано решение, не должно незаметно измениться. Предпочтительный вариант — сериализовать decision и эффект транзакцией/authority на стороне sink. Если эффект внешний и атомарная транзакция недоступна, требуется короткоживущий одноразовый capability с fencing/version и повторная валидация на принимающей стороне. Простая проверка в API handler перед enqueue недостаточна.

### 5.5. Hostile schedule: authorization changes after queueing

1. В момент T0 principal имеет ACL на объект; событие помещается в outbox.
2. В T1 ACL отозван, цель использования изменена или получатель исключён из membership.
3. В T2 worker забирает старое событие и отправляет его по ранее разрешённой записи.
4. Если worker использует только сохранённый preflight decision, он раскрывает данные по уже недействующей политике.
5. Корректная final fence проверяет текущие ACL/purpose/recipient revision и отвергает dispatch.

Дополнительные варианты: токен отозван, но introspection cache stale; destination alias заменён; событие было допустимо для recipient A, но outbox направил его recipient B; между enqueue и dispatch объект перешёл в restriction/erasure.

**Что доказано:** RFC revocation допускает распространение не мгновенно; RAR/audience дают части authorization context; Zanzibar демонстрирует важность согласованной ACL-проверки.  
**Что является выводом:** повторная проверка у финального side effect и атомарность/фенсинг. Ни один из источников не описывает готовый полный протокол Amai dispatch.

---

## 6. Тема D — provenance и replay-safe receipt для accepted semantic use (WMA)

### 6.1. Provenance — описание происхождения, не proof of truth

W3C PROV-O — W3C Recommendation от 30 апреля 2013 г. — предоставляет модель для Agent, Entity, Activity, Association, Attribution и Derivation. Например, prov:wasDerivedFrom описывает связь производного Entity с источником. Эта модель полезна для явного происхождения семантического утверждения. Она не обеспечивает криптографическую аутентификацию, не выбирает доверенную authority и не доказывает реальное принятие содержимого получателем. [S19]

### 6.2. Signed attestation связывает statement и subject, но не доказывает смысловую истинность

in-toto Attestation Framework v1.2.0 опубликован как подписанный GitHub release 18 марта 2026 г. Release включает изменения envelope specification, predicate types и обновлённые predicates. [S20]

**ADAPT:** typed predicate/envelope и привязка к subject digest могут служить форматом для свидетельства вида «такой issuer заявил, что такой объект/claim был обработан при таком контексте».

**Ограничение:** цифровая подпись подтверждает, что определённый ключ подписал определённое содержимое. Она не доказывает, что смысловое утверждение правильно, что signer имел полномочие принимать его, что recipient действительно его понял или что subsequent use соответствовал цели. Для этих выводов нужна доверенная receipt authority и проверяемый процесс приёма.

### 6.3. Event identity и идемпотентность — не одно и то же

CloudEvents v1.0.2 — текущий опубликованный stable release, указанный upstream как latest на момент исследования. Issue #331 о границах уникальности eventID закрыт как completed; PR #391 был merged 16 мая 2019 г. и уточнил scope uniqueness. [S21, S22]

CloudEvents source + id позволяют идентифицировать событие в пределах определённого producer/source context и могут помочь consumer распознавать retransmission. Но стандарт не определяет durable storage, atomic commit, exactly-once semantic effect или восстановление dedupe state после rollback. Consumer должен сам сохранять ключ обработки и связывать его с side effect.

Idempotency-Key HTTP Header Field draft-08 датирован 22 октября 2026 г. и истекает 25 апреля 2027 г.; он имеет статус active Internet-Draft, Intended Status: Standards Track, но ещё не является RFC. Документ полезен как развивающийся pattern для повторов non-idempotent HTTP actions; его статус необходимо отслеживать, не выдавая draft за принятый стандарт. [S24]

### 6.4. Fresh nonce не означает fresh claim

RFC 9334 (RATS Architecture, январь 2023, Informational) описывает freshness models с timestamp и nonce. Nonce требует, чтобы verifier хранил состояние generated nonces; при этом RFC отдельно предупреждает: verifier не может полагаться только на nonce, чтобы сделать свежим значение Claim, которое могло быть сформировано задолго до отправки nonce. Для оценки возраста underlying claim требуется доверенный timestamp/epoch/measurement evidence от attester. [S23]

**DERIVED:** если receipt свежая, но связана с устаревшим claim digest или не подтверждает время/версию источника, новая подпись не делает факт актуальным.

### 6.5. Разделение decision, permission, delivery и semantic use

Предлагается сохранять как различные концептуальные сущности:

- **Authorization decision evidence:** почему действие было разрешено — principal, recipient, purpose, объект, policy revision и результат policy evaluation.
- **Disclosure/dispatch permit:** одноразовое и ограниченное полномочие передать конкретное содержимое конкретному получателю.
- **Semantic-use receipt:** свидетельство, что конкретный recipient в указанном контексте признал/принял конкретный claim и выбрал результат семантического действия.
- **WMA reinforcement decision:** отдельное решение о том, можно ли использовать это свидетельство для повышения долговременного веса memory item.

Нельзя подменять одно другим. Получение сообщения не доказывает его принятие; успешная доставка не доказывает корректность; подпись не доказывает истинность; permission не доказывает, что разрешённая цель фактически соблюдалась.

### 6.6. Кандидатная структура SemanticUseReceipt

Это HYPOTHESIS для последующего проектирования, не утверждение о существующей схеме Amai:

- receipt_id и issuer/authority identity;
- authority key epoch / trust-root version и, если используется transparency, проверенный checkpoint;
- recipient identity и tenant/project;
- digest конкретного claim, версия объекта и цепочка provenance;
- semantic action: accepted / rejected / ignored / deferred; доставка не считается accepted;
- purpose/task/contract identifier и их версии;
- decision evidence и policy revision, на основании которых use был разрешён;
- точный digest результата/use-effect, который предполагается закрепить;
- issued_at / expires_at, одноразовый nonce, monotonic sequence или epoch;
- replay/deduplication key;
- signature и способ проверки status/revocation key;
- связь receipt с durable application result: pending / consumed / applied / rejected.

Поле «accepted» должно иметь точную семантику: acceptance конкретным recipient в конкретном contract, а не бинарный универсальный verdict о истинности claim.

### 6.7. Replay/crash schedule

Надёжная обработка должна выдерживать оба окна:

- receipt получен, помечен consumed, но процесс падает до durable reinforcement;
- reinforcement записан, но ответ/ack не отправлен, поэтому отправитель повторно доставляет тот же receipt.

В первом случае система не должна навсегда потерять законное применение; во втором не должна применить эффект второй раз. Значит, dedupe state и application effect должны быть связаны транзакцией или атомарным protocol на одной стороне authority. Повтор с тем же ключом и тем же payload возвращает исходный результат; тот же ключ с другим payload — conflict; повтор с другим recipient, tenant, purpose, policy revision или claim digest не должен совпадать с исходным receipt.

### 6.8. Hostile schedules для semantic-use authority

1. **Fresh nonce / stale evidence:** issuer получает свежий nonce и подписывает старый claim без свежего source measurement. Проверка nonce проходит, но underlying claim остаётся старым; RFC 9334 явно указывает этот предел.
2. **Replay to another recipient:** receipt для recipient A воспроизводится в recipient B; recipient входит в подписанный payload и проверяется final fence.
3. **Cross-tenant replay:** одна receipt переносится в другой project/tenant; scope должен быть частью signed identity и dedupe key.
4. **Payload substitution:** один receipt_id повторно используется с иным claim/effect digest; обработчик отклоняет конфликт.
5. **Revoked issuer:** receipt подписана key, который был отозван или чей trust-root epoch устарел; подпись криптографически корректна, но authority уже не действительна.
6. **Authority rollback:** восстановление WMA store возвращает состояние до consumption; независимая receipt sequence/high-water mark не должна быть откатана вместе с ним.
7. **Delivery vs acceptance confusion:** получатель получил payload, но явно не выполнил accepted action; reinforcement остаётся запрещённым.
8. **Crash between consume/effect:** повторная доставка после потери ответа не создаёт повторный reinforcement или противоречивый consumed state.

**Текущее решение для WMA:** пока не выбраны authority, semantics of accepted и durable receipt/replay protocol, принятый semantic use не доказан. Поэтому WMA остаётся ephemeral/non-reinforcing. Нельзя усиливать вес memory item только из-за retrieval, forwarding, dispatch, read или наличия подписи источника.

---

## 7. Сводная матрица hostile schedules и требуемых свойств

| № | Сценарий | Недостаточный контроль | Требуемое свойство-кандидат |
|---|---|---|---|
| T1 | Restore старой копии store возвращает устаревший membership/root | Подпись старого локального root | Независимый monotonic root version / witness checkpoint |
| T2 | Root rotation crash между сохранением root и cleanup/recovery | Несогласованные шаги rotate/revoke/delete | Crash-consistent state machine, replayable transition и high-water mark |
| T3 | Один log выдаёт разные signed tree heads разным клиентам | Signature + inclusion proof одного log | Независимые witnesses/monitors и сравнение consistency checkpoints |
| D1 | PITR возвращает объект, удалённый после backup | Tombstone только внутри БД | Внешний erasure authority + quarantine + replay до serving |
| D2 | Restore восстанавливает ограниченные данные | Отсутствие restriction replay | Отдельный restriction state, legal disposition и fail-closed restore |
| A1 | ACL отозвана после enqueue | Проверка только при enqueue | Current ACL revision check у final side-effect fence |
| A2 | Получатель заменён после разрешения | Authorization без recipient binding | Подписанный recipient/audience и проверка на sink |
| A3 | Purpose изменён между проверкой и доставкой | Общий scope token / свободный текст | Typed purpose, task/contract version и final policy evaluation |
| A4 | Token revocation ещё не дошла до worker | Кешированный active=true | Revocation/freshness policy и fail-closed на критичной границе |
| W1 | Повторная доставка после crash | Event ID без persistent dedupe | Устойчивая receipt state + атомарное применение эффекта |
| W2 | Fresh nonce связан со старым claim | Только nonce | Trusted source version/time/epoch и freshness appraisal |
| W3 | Получение трактуется как принятие | Delivery receipt | Explicit recipient acceptance receipt с точной семантикой |
| W4 | Receipt переигрывается после PITR | Local consumed flag в той же БД | Независимая monotonic receipt sequence / durable replay authority |

---

## 8. Что рекомендовано сохранить как архитектурные инварианты для следующего решения

Ниже не утверждённые требования реализации, а ограниченный набор инвариантов-кандидатов для следующего design decision:

1. **Separate trust domain:** expected membership, key epochs и high-water marks должны быть проверяемы из домена, который не откатывается вместе с основным объектным хранилищем.
2. **Monotonic transitions:** root version, erasure sequence, policy revision и receipt sequence не должны уменьшаться при restore/failover; источник монотонности должен быть назван и проверен.
3. **Explicit legal disposition:** erase, restrict, retain-under-exception и beyond-use backup — разные состояния с разными правилами и сроками.
4. **Restore quarantine:** ни один восстановленный store не получает право на serving/dispatch, пока не сверены внешние trust, erasure и restriction authorities.
5. **Recipient-bound final authorization:** решение о dispatch привязано к конкретному recipient, resource, action, purpose, объекту и policy revision.
6. **Atomic or fenced side effect:** проверка актуального решения и побочный эффект должны иметь согласованный порядок и защиту от TOCTOU.
7. **Typed evidence, not generic signed blob:** provenance, authorization decision, delivery и accepted semantic use имеют разные типы.
8. **No silent reinforcement:** WMA reinforcement разрешён только при действительном receipt от выбранной trust authority; отсутствие/неопределённость authority означает ephemeral/non-reinforcing.
9. **Replay safety:** устойчивый dedupe ключ, payload binding, единый transactional/fenced outcome и определённая реакция на повтор после crash/restore.
10. **Counter-evidence is part of design:** root rotation/recovery, transparency witnessing и idempotency не следует принимать только по позитивному happy path; upstream истории TUF и Rekor показывают, что подход может быть отозван, упрощён или удалён после эксплуатационного опыта.

---

## 9. Отдельно: что исследование НЕ доказывает

- Оно не проверяет наличие или отсутствие любого из описанных механизмов в Amai.
- Оно не доказывает, что конкретный компонент Amai является trust root, erasure authority, dispatch sink или receipt issuer.
- Оно не устанавливает, какой юридический режим применяется к каждому виду данных и какой срок retention/backup оправдан.
- Оно не превращает GDPR Article 17 в безусловное требование стирать все данные и все backups в каждом случае; исключения и restriction должны оцениваться по конкретным основаниям.
- Оно не доказывает, что NIST media sanitization guidance решает logical row/object erasure.
- Оно не доказывает, что один transparency log или его подписанный checkpoint исключает equivocation/split-view.
- Оно не предполагает, что Rekor v1.4.0 поддерживает witnessing/stable checkpoints; upstream сообщает обратное.
- Оно не доказывает, что подпись in-toto или PROV provenance равна истинности или semantic acceptance.
- Оно не объявляет Idempotency-Key draft стандартом.
- Оно не выполняет local implementation applicability crosswalk; это отдельный шаг под отдельным разрешённым scope после снятия соответствующих ограничений.

---

## 10. Реестр источников

Дата доступа ко всем online sources: **15 ноября 2026 г.** Версия/статус указываются по официальной странице или upstream state на дату проверки.

| ID | Источник / версия / дата | Класс | Что использовано и ограничения |
|---|---|---|---|
| **S01** | [The Update Framework Specification 1.0.37](https://theupdateframework.github.io/specification/v1.0.37/), modified 8 Oct 2026 | DOCUMENTED_PRIMARY | Root transition: dual threshold old/new root, exact N+1, non-volatile persistence, expiry; §5.3–5.4. Software-update threat model; не protocol для Amai ACL. |
| **S02** | [Sigstore Security Model](https://docs.sigstore.dev/about/security/), current docs at access date | DOCUMENTED_PRIMARY | Public root signing ceremony, rotation of five keyholders from different organizations, TUF principles. Rolling docs; не измерение независимости этих domains. |
| **S03** | [RFC 9162 — Certificate Transparency v2.0](https://www.rfc-editor.org/rfc/rfc9162.html), Dec 2021, Experimental | DOCUMENTED_PRIMARY | Merkle trees/STH/security considerations; gossip described as active research and not defined by RFC. |
| **S04** | [Sigstore Rekor architecture: rekor-spec.md](https://github.com/sigstore/architecture-docs/blob/main/rekor-spec.md), upstream main, unversioned design document | DOCUMENTED_PRIMARY / DESIGN | Stable checkpoints and multiple witnesses / split view. Main-branch design; не гарантия присутствия в конкретной версии. |
| **S05** | [Rekor v1.4.0 CHANGELOG](https://github.com/sigstore/rekor/blob/v1.4.0/CHANGELOG.md), release 2025 | OBSERVED_UPSTREAM | Removal of stable checkpoint from Rekor v1; witnessing stated as future Rekor v2 work. |
| **S06** | [TUF issue #269](https://github.com/theupdateframework/specification/issues/269), opened 22 Jan 2023, closed 26 Jan 2023 as not_planned | OBSERVED_UPSTREAM | Discussion of ambiguity/crash window/rollback risks in fast-forward recovery. Issue comments are design discussion, not a formal vulnerability verdict. |
| **S07** | [TUF PR #150](https://github.com/theupdateframework/specification/pull/150), created 25 Feb 2021, still open at access date | OBSERVED_UPSTREAM | Proposal to clarify fast-forward recovery; not merged, cannot be cited as shipped behavior. |
| **S08** | [PostgreSQL 18 — Continuous Archiving and PITR](https://www.postgresql.org/docs/18/continuous-archiving.html), PostgreSQL 18; 18.7 released 12 Nov 2026 | DOCUMENTED_PRIMARY | Recovery to previous time, WAL timeline branching and restoring pre-event state. Does not describe external erasure replay; that is DERIVED. |
| **S09** | [Regulation (EU) 2016/679 (GDPR)](https://eur-lex.europa.eu/eli/reg/2016/679/oj/eng/), 27 Apr 2016; OJ 4 May 2016 | LEGAL_PRIMARY | Articles 17, 18 and 19: erasure grounds/exceptions, restriction, notification to recipients. The analysis must be applied to particular processing/retention facts. |
| **S10** | [EDPB CEF right-to-erasure report announcement](https://www.edpb.europa.eu/news/edpb-identifies-challenges-hindering-the-full-implementation-of-the-right-to-erasure_en), 18 Feb 2026 | REGULATORY_PRIMARY | 32 DPAs and 764 controller responses; coordinated enforcement context. |
| **S11** | [EDPB CEF 2025 Right to Erasure — Annex 1 PDF](https://www.edpb.europa.eu/system/files/documents/2026-02/edpb_cef-report_2025_right-to-erasure_annex_en.pdf), page 49 | REGULATORY_PRIMARY | Specific DPA-reported backup issue: lack of process preventing deleted/restricted data restoration from unadjusted backup. This is a specific national report, not prevalence across all controllers. |
| **S12** | [ICO Right to Erasure guidance](https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/individual-rights/individual-rights/right-to-erasure/), current page at access date | REGULATORY GUIDANCE | Backup data may be beyond use until overwritten; page states guidance under review due Data (Use and Access) Act. UK-specific, not EU law. |
| **S13** | [NIST SP 800-88 Rev. 2](https://csrc.nist.gov/pubs/sp/800/88/r2/final), final 26 Sep 2025; supersedes Rev.1 | STANDARD / GUIDANCE | Media sanitization and cryptographic erase program; not logical database/object-level deletion protocol. |
| **S14** | [RFC 7009 — OAuth 2.0 Token Revocation](https://www.rfc-editor.org/rfc/rfc7009.html), Aug 2013, Standards Track | DOCUMENTED_PRIMARY | Revocation propagation delay and client/resource-server boundary. |
| **S15** | [RFC 7662 — OAuth 2.0 Token Introspection](https://www.rfc-editor.org/rfc/rfc7662.html), Oct 2015, Standards Track | DOCUMENTED_PRIMARY | Token active state; semantics depend on authorization server, distinct from object ACL/purpose. |
| **S16** | [RFC 9396 — OAuth 2.0 Rich Authorization Requests](https://www.rfc-editor.org/rfc/rfc9396.html), May 2023, Standards Track | DOCUMENTED_PRIMARY | authorization_details for fine-grained authorization data; does not prescribe universal purpose grammar. |
| **S17** | [RFC 8707 — Resource Indicators for OAuth 2.0](https://www.rfc-editor.org/rfc/rfc8707.html), Feb 2020, Standards Track | DOCUMENTED_PRIMARY | Audience restriction to named protected resource(s); not final object/recipient ACL. |
| **S18** | [Zanzibar: Google’s Consistent, Global Authorization System](https://www.usenix.org/conference/atc19/presentation/pang), USENIX ATC 2019 | PRIMARY RESEARCH | Authorization system and consistency/order model. Peer-reviewed system design, not universal dispatch standard. |
| **S19** | [W3C PROV-O](https://www.w3.org/TR/prov-o/), W3C Recommendation, 30 Apr 2013 | DOCUMENTED_PRIMARY | Provenance ontology: entities, agents, activities, derivations. Not crypto authentication or acceptance proof. |
| **S20** | [in-toto Attestation Framework v1.2.0 release](https://github.com/in-toto/attestation/releases/tag/v1.2.0), 18 Mar 2026 | OBSERVED_UPSTREAM | Signed release and changes to envelope/predicate types. Framework format does not prove the semantic truth or receiver acceptance of a claim. |
| **S21** | [CloudEvents ce@v1.0.2 release](https://github.com/cloudevents/spec/releases/tag/ce%40v1.0.2), latest stable release shown at access date | OBSERVED_UPSTREAM | Stable release identifier. The spec's event identity is not an exactly-once durable effect protocol. |
| **S22** | [CloudEvents issue #331](https://github.com/cloudevents/spec/issues/331), closed as completed; [PR #391](https://github.com/cloudevents/spec/pull/391), merged 16 May 2019 | OBSERVED_UPSTREAM | Discussion and clarification of source/eventID uniqueness scope. Does not define consumer persistence/transaction semantics. |
| **S23** | [RFC 9334 — RATS Architecture](https://www.rfc-editor.org/rfc/rfc9334.html), Jan 2023, Informational | DOCUMENTED_PRIMARY | Nonce and timestamp freshness; nonce alone does not prove underlying claim is recent. |
| **S24** | [Idempotency-Key HTTP Header Field draft-08](https://datatracker.ietf.org/doc/draft-ietf-httpapi-idempotency-key-header/08/), 22 Oct 2026; expires 25 Apr 2027 | ACTIVE INTERNET-DRAFT | Replay-safe HTTP request identifier proposal. Not an RFC or final standard at access date. |
| **S25** | [Rekor PR #1461](https://github.com/sigstore/rekor/pull/1461), merged 14 May 2023 | OBSERVED_UPSTREAM | Added periodic stable checkpoints in Rekor v1 to enable witness/gossip workflow at that time. |
| **S26** | [Rekor PR #2537](https://github.com/sigstore/rekor/pull/2537), merged 28 Jul 2025 | OBSERVED_UPSTREAM | Removed stable checkpoint functionality; PR says it was unused and witnessing moves to v2. |
| **S27** | [Rekor issue #1566](https://github.com/sigstore/rekor/issues/1566), closed after client specifications mandated inclusion proofs | OBSERVED_UPSTREAM | SET vs inclusion proof semantics; a log commitment is not equivalent to a client-verifiable inclusion proof. |
| **S28** | [Rekor issue #2136](https://github.com/sigstore/rekor/issues/2136), closed as completed 29 Aug 2025 | OBSERVED_UPSTREAM | Stable checkpoint storage via MySQL work; maintainer noted it would become obsolete in Rekor v2. Later PR #2537 and v1.4.0 changelog supersede assumptions about present v1 support. |

---

## 11. Финальная позиция

Внешнее prior-art даёт полезные, но раздельные механизмы:

- root rotation / anti-rollback требует независимого bootstrap trust, threshold chain, monotonic high-water mark и expiry;
- erasure после PITR требует authority, которую нельзя откатить вместе с data plane, и restore reconciliation до serving;
- final dispatch требует проверки текущего recipient/purpose/ACL непосредственно перед эффектом;
- semantic WMA reinforcement требует доказательства принятия claim конкретным получателем, trusted issuer/authority, replay protection и durable связь receipt с эффектом.

Ни один источник не предоставляет универсальную готовую модель, которая автоматически закрывает все четыре направления. Самый важный неразрешённый вопрос — **кто является независимой receipt authority для accepted semantic use и на каком проверяемом событии система разрешает WMA reinforcement**. До решения этого вопроса WMA должен оставаться ephemeral/non-reinforcing.

Это завершённый внешний research synthesis в пределах H1 scope. Он не является реализационным разрешением, post-audit, доказательством текущего поведения Amai или техническим принятием какой-либо Graph Core revision.
