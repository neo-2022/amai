# H1 — независимая проверка достижимости CVE-2026-103484 в Amai PostgreSQL

**TaskCtl:** `AMAI-20261203-f20d5c75`  
**AWC assignment message:** `825859ff-41d0-4527-b4ff-cd7265b7f00a`  
**correlation:** `H0-H1-CVE-2026-103484-REACHABILITY-REVIEW-20261203`  
**executorGeneration:** `1`  
**assignmentEpoch:** `3`  
**TaskCtl executor session:** `248eda0f-0c93-43ca-b124-b8725fa4cefb`  
**Область:** один назначенный Compose-контейнер `ami-postgres`, шесть явно перечисленных БД; статические входы — только шесть immutable READ pins из TaskCtl.  
**Режим:** read-only; изменений исходников, ролей, DDL, пакетов, БД, контейнера или конфигурации не выполнялось.

## 1. Итог

**Статус проверки:** не экспонировано в проверенном runtime на момент наблюдения.

В назначенном контейнере и во всех шести БД **не обнаружен установленный или доступный pgvector**. Не обнаружены тип `vector`, access method `ivfflat`, IVFFlat operator classes, IVFFlat indexes или столбцы типа `vector`. В PostgreSQL container filesystem отсутствует точный control file `/usr/share/postgresql/16/extension/vector.control`.

Следовательно, на момент проверки в этом конкретном runtime отсутствуют обязательные предпосылки для выполнения уязвимого IVFFlat index build, описанного CVE-2026-103484. Это обоснованный вывод о текущей неэкспозиции **только указанного контейнера и шести проверенных БД**, а не заключение обо всех средах Amai.

### 1.1. Первичные источники CVE

- PostgreSQL announce сообщает, что pgvector **0.8.7** исправляет buffer overflow при IVFFlat index build: [pgvector 0.8.7 Released, 2026-10-05](https://www.postgresql.org/about/news/pgvector-087-released-3392/).
- NVD указывает затронутые версии pgvector ниже 0.8.7 и статус **Awaiting Enrichment**. CVSS 3.1 8.8 HIGH приведён как оценка PostgreSQL CNA; это не самостоятельная оценка NVD: [NVD CVE-2026-103484](https://nvd.nist.gov/vuln/detail/CVE-2026-103484).
- Red Hat описывает обязательное условие эксплуатации — authenticated DB user с разрешением создавать таблицы и vector indexes; отдельно указывает, что deployment без включённого optional pgvector package не экспонирован: [Red Hat CVE-2026-103484](https://access.redhat.com/security/cve/cve-2026-103484).

Одновременно подтверждён важный остаточный путь: роль `PUBLIC` имеет `TEMPORARY` во всех шести базах; поэтому `ami_app` и `ami_indexer` эффективно имеют `TEMP`, хотя у них нет DB `CREATE`, schema `CREATE` и владения таблицами. При будущем добавлении pgvector отсутствие прав на обычные схемы само по себе не будет достаточным доказательством невозможности временного IVFFlat index build. Перед любым включением расширения требуется повторная проверка типа, operator class, extension ACL и возможностей временных relations.

## 2. Идентификация runtime

Проверен только назначенный контейнер `ami-postgres`.

| Поле | Наблюдение |
|---|---|
| Compose image | `postgres:16` |
| Container ID | `b36a263644dee51058ea37bbc88dfdb2f88d1454ecb15da356e83bbe5fa5f247` |
| Resolved image ID | `sha256:f8e2cc2a36ddb8700e639570f0bc70d0c1495951ba61df903a015dc87db07d02` |
| Container state | `running` |
| Health | `healthy` |
| PostgreSQL server | `16.14 (Debian 16.14-1.pgdg13+1)` |
| server_version_num | `160014` |
| `vector.control` | отсутствует по точному пути `/usr/share/postgresql/16/extension/vector.control` |

Фильтр `docker ps` по точному имени `/ami-postgres` вернул один назначенный контейнер. Другие контейнеры, Docker contexts, hosts, удалённые endpoints и внешние БД не исследовались.

## 3. Проверенные БД и каталоги

Каждая БД открывалась локальным socket connection с существующим `POSTGRES_USER`; для первого подключения использовался `POSTGRES_DB`. Значения переменных окружения и секреты не выводились. Для каждой БД весь SQL выполнялся внутри отдельного `BEGIN READ ONLY ... COMMIT`.

| БД | PostgreSQL | UTC-время каталожного снимка |
|---|---|---|
| `agent_memory_index` | 16.14 | 2026-12-03 04:36:45.402970 |
| `amai_bench` | 16.14 | 2026-12-03 04:37:04.386947 |
| `amai_migrate_check` | 16.14 | 2026-12-03 04:37:04.418890 |
| `amai_migration_rehearsal_20261023` | 16.14 | 2026-12-03 04:37:04.450568 |
| `amai_test` | 16.14 | 2026-12-03 04:37:04.479164 |
| `postgres` | 16.14 | 2026-12-03 04:37:04.508809 |

Для каждой БД подтверждены `datistemplate=false`, `datallowconn=true` и совпадение `current_database()` с ожидаемым именем.

В каждой из шести БД результаты одинаковы:

| Проверка | Результат |
|---|---:|
| `pg_available_extensions WHERE name='vector'` | 0 строк |
| `pg_available_extension_versions WHERE name='vector'` | 0 строк |
| `pg_extension WHERE extname='vector'` | 0 строк |
| `pg_type WHERE typname='vector'` | 0 строк |
| `pg_am WHERE amname='ivfflat'` | 0 строк |
| `pg_opclass` для access method `ivfflat` | 0 строк |
| IVFFlat indexes через `pg_index` / `pg_class` / `pg_am` | 0 строк |
| пользовательские columns с типом `vector` | 0 строк |

### 3.1. Выполненный набор SQL-проверок

В каждой БД внутри read-only transaction выполнены каталожные запросы следующих групп:

1. `current_database()`, `current_user`, `current_setting('server_version')`, `current_setting('server_version_num')`, `clock_timestamp()`.
2. Наличие и версии расширения: `pg_available_extensions`, `pg_available_extension_versions`, `pg_extension`; включая доступные поля `superuser` и `trusted`.
3. Тип `vector` и его schema/owner: `pg_type`, `pg_namespace`.
4. Access method, operator classes и существующие индексы: `pg_am`, `pg_opclass`, `pg_index`, `pg_class`, `pg_namespace`.
5. Все пользовательские relation columns типа `vector`: `pg_attribute`, `pg_type`, `pg_class`, `pg_namespace`.
6. Привилегии ролей: `pg_roles`, `has_database_privilege(...,'CREATE')`, `has_database_privilege(...,'TEMP')`.
7. Права `USAGE` и `CREATE` на все обнаруженные пользовательские схемы через `has_schema_privilege`.
8. Прямые membership edges и параметры `INHERIT` / `SET`: `pg_auth_members`; эффективные `MEMBER`, `SET`, `USAGE` через `pg_has_role`.
9. Владение обычными и partitioned tables, а также членство/возможность `SET ROLE` в роли владельца: `pg_class`, `pg_namespace`, `pg_roles`, `pg_has_role`.
10. ACL БД через `aclexplode` — отдельно право `PUBLIC TEMPORARY`.

Ни одна пользовательская таблица, строка приложения или содержимое данных не читались.

## 4. Права и пути достижимости

### 4.1. Роли

В каждой из шести БД каталог `pg_roles` и эффективные DB privileges дали одинаковый результат:

| Роль | Superuser | Create DB | Create role | Replication | Bypass RLS | Inherit | Login | DB CREATE | DB TEMP |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `ami_admin` | да | да | да | да | да | да | да | да | да |
| `ami_app` | нет | нет | нет | нет | нет | нет | да | нет | да |
| `ami_indexer` | нет | нет | нет | нет | нет | нет | да | нет | да |

`ami_admin` является superuser и представляет привилегированную границу управления PostgreSQL. `ami_app` и `ami_indexer` не являются superuser, не имеют DB `CREATE`, `CREATEROLE`, `REPLICATION` или `BYPASSRLS`; `rolinherit=false`.

### 4.2. PUBLIC TEMPORARY

Каталожная проверка `aclexplode` фактического/default database ACL подтвердила право `TEMPORARY` у `PUBLIC` в каждой из шести БД. Корректное имя поля в `aclexplode` — `TEMPORARY`; сокращение `TEMP` используется функцией `has_database_privilege`.

Это согласуется с результатом эффективной проверки: `ami_app` и `ami_indexer` имеют `TEMP=true` во всех шести БД. Это **подтверждённое право**, а не гипотеза.

### 4.3. Права на схемы

В проверенных пользовательских схемах ни одна из двух service roles не имеет `CREATE`.

| БД | Схема | ami_app USAGE/CREATE | ami_indexer USAGE/CREATE |
|---|---|---|---|
| `agent_memory_index` | `ami` | да / нет | да / нет |
| `agent_memory_index` | `public` | да / нет | да / нет |
| `amai_bench` | `ami` | да / нет | нет / нет |
| `amai_bench` | `public` | да / нет | да / нет |
| `amai_migrate_check` | `ami` | да / нет | нет / нет |
| `amai_migrate_check` | `public` | да / нет | да / нет |
| `amai_migration_rehearsal_20261023` | `ami` | да / нет | нет / нет |
| `amai_migration_rehearsal_20261023` | `public` | да / нет | да / нет |
| `amai_test` | `ami` | да / нет | нет / нет |
| `amai_test` | `public` | да / нет | да / нет |
| `postgres` | `public` | да / нет | да / нет |

В `postgres` схема `ami` отсутствует.

### 4.4. Membership и table ownership

В `pg_auth_members` не найдено прямых membership rows, в которых `ami_app`, `ami_indexer` или `ami_admin` выступают членом либо предоставляемой ролью. Эффективные проверки `pg_has_role(service_role, ami_admin, 'MEMBER'/'SET'/'USAGE')` вернули `false` для `ami_app` и `ami_indexer` во всех БД.

Количество обычных и partitioned tables, которыми владеют роли, либо для которых service role может использовать членство/SET ROLE в роли-владельце:

| БД | ami_admin owns | ami_app owns / owner-membership / SET / USAGE | ami_indexer owns / owner-membership / SET / USAGE |
|---|---:|---:|---:|
| `agent_memory_index` | 63 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| `amai_bench` | 58 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| `amai_migrate_check` | 63 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| `amai_migration_rehearsal_20261023` | 63 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| `amai_test` | 56 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| `postgres` | 0 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |

Следовательно, у двух service roles нет подтверждённого пути построения индекса на существующей постоянной таблице через владение или членство в роли-владельце. Это не отменяет отдельный TEMP capability, рассмотренный выше.

## 5. Статические входы: PRE/POST целостность

Каждый из шести входов был проверен до чтения и после runtime-запросов. PRE и POST совпадают по SHA-256, размеру, inode, device, link count, mode и mtime/ctime. Все файлы — regular files, `nlink=1`. Для чтения использовались именно workspace roots, в которых лежали закреплённые inode: H0 triage note — `/home/art/amai-workbench`, остальные пять входов — `/home/art/agent-memory-index`.

| Вход | Lines | Bytes | Mode | Device:inode | SHA-256 (PRE = POST) |
|---|---:|---:|---:|---|---|
| `notes/research/CVE-2026-103484_PGVECTOR_IVFFLAT_REACHABILITY_TRIAGE_20261203.md` | 126 | 10528 | 0600 | 66306:112628991 | `90461c40719166de661d3f77e8613fe87f4193e423c375db782255b029d6cb2b` |
| `compose.yaml` | 124 | 3759 | 0664 | 66306:109707275 | `304027f9aad70a70dd27aefc9ee69b905e41bc1d759029b4a37f703dd85ff78d` |
| `config/postgres/postgresql.conf.tpl` | 5 | 184 | 0664 | 66306:109848813 | `e4ae53045281c5fe95b1a591a8eed0cbf9529447504a2638be74526d3a351387` |
| `sql/000_bootstrap.sql` | 6932 | 277362 | 0664 | 66306:109840082 | `c9071808b68fdc4e16b2fb7c698340514c1428dec49b2420a3870fe1368d8a28` |
| `Cargo.toml` | 69 | 2597 | 0600 | 66306:109740562 | `cdd8ecabe878a15dbed61a36bff25cbef6c5ed298d84a5efffbf1c5d585d2a07` |
| `Cargo.lock` | 6507 | 158799 | 0664 | 66306:109707267 | `60db91c830c02637c9e5d5b95420e24beb5ede2e19f5b6948eec883dda34feff` |

Точечная проверка маркеров `CREATE EXTENSION`, `pgvector`, `ivfflat` в SQL bootstrap и Cargo manifests/lock дала единственное совпадение: `sql/000_bootstrap.sql:1 CREATE EXTENSION IF NOT EXISTS pgcrypto;`. В `Cargo.toml` и `Cargo.lock` упоминаний pgvector/IVFFlat нет. `compose.yaml` задаёт обычный образ `postgres:16`; Qdrant используется как отдельный сервис. В пятистрочном `postgresql.conf.tpl` нет настроек pgvector или preload этого расширения.

Выходной файл `#297` отсутствовал на PRE-проверке до его создания.

## 6. Оценка CVE и остаточного риска

| Область | Оценка | Обоснование |
|---|---|---|
| CVE-2026-103484: IVFFlat build в текущем назначенном runtime | **Не экспонировано** | Нет пакета/control file, extension availability/install, `vector` type, IVFFlat AM/operator class/index/columns во всех шести БД. |
| TEMP-путь для service roles | **Право подтверждено; CVE-путь сейчас неприменим** | `PUBLIC TEMPORARY` во всех шести БД; однако отсутствуют pgvector и объекты, необходимые для IVFFlat. Реальный `CREATE TEMP TABLE` / `CREATE INDEX` не запускался и не должен запускаться в рамках этой задачи. |
| Постоянная таблица / index ownership path у service roles | **Не обнаружен** | Нет DB/schema CREATE, table ownership, membership/SET ROLE в владельцев. |
| Привилегированное добавление расширения | **Остаточный контрольный риск** | `ami_admin` — superuser; будущая модификация образа/пакета и установка расширения изменят текущую модель достижимости. |
| Другие PostgreSQL instances / внешние среды | **OWNER-UNKNOWN / вне области** | Проверялся только назначенный контейнер и шесть указанных БД. |

### Условия повторного допуска pgvector

До будущего добавления/установки pgvector в этом контуре H0 следует потребовать:

1. upstream pgvector **не ниже 0.8.7** либо документированное подтверждение vendor backport, закрывающего CVE-2026-103484 и применимые предшествующие build defects;
2. проверку фактических `trusted` / `superuser` свойств extension для конкретного пакета и версии;
3. повторную оценку `PUBLIC TEMPORARY` и эффективных TEMP прав service roles; отдельно проверить, какие type/operator-class privileges и build paths реально доступны;
4. сохранение отсутствия DB/schema CREATE и owner-role membership у service roles, если это соответствует эксплуатации;
5. read-only release gate, который проверяет installed extension/version и доступные extension files в каждом целевом PostgreSQL database/image, а не только Cargo dependencies или Compose tag.

Не следует автоматически отзывать `TEMPORARY`: это право может использоваться прикладными компонентами. Изменение ACL — отдельное решение H0 после оценки совместимости и эксплуатационного влияния. Нельзя считать отсутствие schema CREATE достаточным компенсирующим контролем при сохранённом TEMP.

### Дополнительное улучшение конфигурации

В `compose.yaml` указан изменяемый image tag `postgres:16`, тогда как runtime сейчас разрешился в конкретный image ID `sha256:f8e2cc2a...`. Рекомендую H0 отдельно рассмотреть pinning PostgreSQL image по digest с контролируемой процедурой обновления. Это не дефект CVE-2026-103484 и не доказательство уязвимости, но уменьшит дрейф между аудитом, воспроизведением и последующим deployment.

## 7. Severity и disposition

- **P0:** не выявлено в проверенной области.
- **P1:** актуальной достижимой экспозиции CVE-2026-103484 в назначенном runtime не выявлено. Перед будущим включением pgvector обязательна повторная проверка; PUBLIC TEMPORARY остаётся значимым условием.
- **P2:** рекомендовать digest pinning образа PostgreSQL; добавить контролируемую проверку extension/version в release gate.
- **P3:** сохранять инвентаризацию PostgreSQL environments и явно отделять локальный runtime от production/внешних баз.

**Disposition H1:** `REPORT-READY — CURRENT ASSIGNED RUNTIME NOT EXPOSED; FUTURE PGVECTOR ENABLEMENT REQUIRES SECURITY GATE`.

Это независимый технический отчёт H1, а не security sign-off, разрешение на внедрение или решение об изменении ACL. Итоговая независимая оценка и принятие результата остаются за H0.

## 8. Ограничения проверки

- Не выполнялись DDL, тестовые `CREATE TEMP TABLE`, `CREATE INDEX` или попытки вызвать потенциально уязвимый build path.
- Не менялись роли, ACL, расширения, пакеты, файлы, конфигурация, БД или container state.
- Не читались пользовательские данные и строки таблиц.
- Не проверялись другие контейнеры, Docker contexts, hosts, внешние endpoints и среды.
- CVE-2026-18022 и CVE-2026-3172 не являются предметом данного задания и здесь не объявляются проверенными.
- Текущий вывод действителен для зафиксированного снимка runtime и времени наблюдения; он не доказывает неизменность состояния после снимка.

**Изменённые проектные файлы:** только этот отчёт `#297`.  
**Код/конфигурация/runtime/database changes:** отсутствуют.
