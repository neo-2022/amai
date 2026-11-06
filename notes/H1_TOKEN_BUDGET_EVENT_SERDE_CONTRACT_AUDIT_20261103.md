# TokenBudgetEvent — bounded serde contract audit

Дата: 2026-11-03  
Task: AMAI-20261023-bfdfb68c (P0, L3)  
Correlation: AMAI-20261103-H1-P0-TOKEN-BUDGET-EVENT-SERDE-CONTRACT-AUDIT  
Исполнитель: H1 account assistant_93484fb647a86136a5c9c93a0822f050

## 1. Scope и результат

Выполнен read-only аудит только объявления TokenBudgetEvent в src/token_budget/token_budget_models.rs:252, его непосредственно предшествующего derive-атрибута и полей структуры до matching outer close.

- Governing derive: :251.
- Объявление структуры: :252.
- Поля: :253–:349.
- Matching outer close: :350.
- Всего: 101 уникальная строка, каждый запрос был отдельным native read с limit=1.
- Максимум по поручению: 140 уникальных строк.
- Строка :351 и любые последующие строки не читались.
- Другие типы, impl, custom serializer/deserializer, helpers, visitors, callers и consumers не читались и не искались.

Аудит отвечает только на явно видимые атрибуты и Rust field types. Он не является проверкой serde round-trip или исторической wire compatibility.

## 2. Source baseline и post-read integrity

Целевой файл: src/token_budget/token_budget_models.rs

| Проверка | До чтения | После чтения |
|---|---:|---:|
| Строки | 715 | 715 |
| Байты | 28 154 | 28 154 |
| SHA-256 | 0a31fa8f616ec3089dee04fe59d9c18ec56c11cfee6d212a1a69268464f5c8a1 | 0a31fa8f616ec3089dee04fe59d9c18ec56c11cfee6d212a1a69268464f5c8a1 |
| Git status для target | clean (пустой вывод git status --short) | clean (пустой вывод git status --short) |

Pre-read fingerprint полностью совпал с architect-provided baseline. Post-read fingerprint и Git status совпали byte-for-byte; исходник не изменялся.

## 3. Lease protocol

1. Выполнен read-only census через tools/locks.sh status. Активной аренды на src/token_budget/token_budget_models.rs в census не было; показанные посторонние записи были просрочены.
2. Первый claim без явного AMAI_SESSION_ID был отклонён штатным helper из-за четырёх активных coordination sessions; lease не создавалась.
3. Через штатный taskctl join зарегистрировано текущее подключение того же account-derived H1 agent. Возобновлена существующая задача AMAI-20261023-bfdfb68c; новый TaskCtl ID не создавался.
4. Получена одна READ lease только на src/token_budget/token_budget_models.rs.
5. Выполнены 101 отдельных однострочных чтений.
6. Выполнена post-read проверка wc -l -c, sha256sum и git status --short; весь fingerprint совпал.
7. READ lease целевого исходника освобождена.
8. Повторный read-only census подтвердил отсутствие аренды на целевой исходник.
9. После проверки отсутствия output note получена одна WRITE lease только на notes/H1_TOKEN_BUDGET_EVENT_SERDE_CONTRACT_AUDIT_20261103.md.
10. Note записан, выполнен полный readback и fingerprint note; WRITE lease освобождена, финальный census проверил отсутствие обеих целевых аренд.

## 4. Точная последовательность source reads

Все вызовы были отдельными запросами DevSpace read с limit=1.

Фактический порядок:
1. :251 — непосредственно предшествующий derive-атрибут.
2. :250 — пустая строка непосредственно перед derive.
3. :252 — объявление pub(crate) struct TokenBudgetEvent.
4. :253–:350 — последовательное чтение каждой строки до matching outer close включительно.

Итого: 1 + 1 + 1 + 98 = 101 уникальный offset. Множество offsets — :250–:350. Порядок первых трёх обращений зафиксирован выше: :251, :250, :252; далее :253, :254, ... :350. Строка :350 — закрывающая скобка структуры. Offset :351 не запрашивался.

Первым фактическим обращением был :251, поскольку предоставленный архитектором диапазон был приблизительным; эта строка оказалась derive-атрибутом, а точное объявление структуры обнаружено на :252. Сразу после этого backward boundary был закрыт пустой строкой :250, затем forward walk продолжен с :253. Ни один read не вышел за непосредственно предшествующий атрибут или тело целевой структуры.

## 5. FACT — serde и struct-level attributes

На строке :251 непосредственно над объявлением находится:

#[derive(Debug, Clone, Serialize, Deserialize)]

Непосредственно перед этим атрибутом (:250) находится пустая строка. В bounded prelude нет отдельного struct-level #[serde(...)] атрибута.

Факты:
- Для типа явно выведены Serialize и Deserialize.
- Также выведены Debug и Clone.
- Struct-level serde(default), deny_unknown_fields, tag, content, rename_all, rename или другие serde-атрибуты в непосредственно управляющем prelude отсутствуют.
- Между полями :253–:349 нет field-level attribute lines.
- На полях не обнаружены явные serde(default), skip, skip_serializing, skip_deserializing, rename, alias, with, flatten, other или иные serde-атрибуты.
- В объявлении нет явных initializer/default expressions для полей.

## 6. FACT — Rust field types и optionality

Объявление содержит 97 полей (:253–:349 включительно). Раскладка непосредственно видимых Rust field types:

| Rust type | Количество | Поля |
|---|---:|---|
| Option<Uuid> | 1 | snapshot_id |
| Option<String> | 7 | context_pack_id, thread_id, turn_id, retrieval_mode, retrieval_scope_signature, followup_of_event_id, resolved_by_event_id |
| Option<u64> | 4 | client_prompt_tokens, assistant_generation_tokens, tool_overhead_tokens, continuity_restore_tokens |
| Option<Value> | 2 | tool_overhead_source, pre_amai_baseline_source |
| String | 54 | event_id, correlation_id, agent_scope, payload_origin, session_id, rolling_window_profile, snapshot_kind, source_kind, traffic_class, measurement_scope, usage_event_schema_version, settlement_statement_version, metering_event_schema_version, usage_lifecycle_model_version, baseline_method_version, quality_method_version, coverage_model_version, metering_freshness_model_version, excluded_taxonomy_version, dedup_contract_version, backfill_policy_version, correction_policy_version, freeze_close_policy_version, late_arrival_policy_version, dispute_policy_version, settlement_lifecycle_model_version, statement_period_governance_version, adjustment_preview_model_version, adjustment_request_schema_version, adjustment_registry_version, rate_card_binding_model_version, telemetry_surface_split_version, event_time_policy_version, billing_policy_version, suitability_model_version, billing_mode, reconciliation_contract_version, margin_model_version, infra_cost_profile_version, contractual_evidence_pack_version, rate_card_version, currency_profile, settlement_status, project, namespace, query, query_hash, query_type, target_kind, cold_warm_state, baseline_strategy, tokenizer, quality_method, quality_tier |
| u64 | 13 | saved_tokens, naive_tokens, context_tokens, recovery_tokens, followup_count, fallback_count, document_hits, symbol_hits_count, file_hits, sources_count, chunks_count, pack_token_count, deduped_token_count |
| i64 | 5 | created_at_epoch_ms, timestamp_utc, occurred_at_epoch_ms, ingested_at_epoch_ms, effective_saved_tokens |
| f64 | 5 | latency_ms, savings_factor, savings_percent, effective_savings_percent, quality_score |
| bool | 6 | baseline_hit_target, amai_hit_target, quality_ok, head_hit_target, needed_followup, fallback_triggered |
| **Total** | **97** | |

По Rust type:
- 14 полей имеют Option<T>.
- Остальные 83 поля имеют non-Option Rust type.
- Это классификация по объявленному типу, а не утверждение о wire-level requiredness при десериализации.
- В структуре нет прямых field declarations типа Vec или Map; два Option<Value> поля остаются типом Value и не анализировались глубже.

## 7. FACT — schema/version and unknown-field declarations

- В struct declaration не обнаружен отдельный serde tag/content discriminator или отдельное struct-level schema-version attribute.
- Внутри есть обычные String-поля с именами, содержащими version, например usage_event_schema_version, settlement_statement_version, metering_event_schema_version и другие model/policy version fields. Это обычные поля структуры; bounded declaration не помечает их как serde tag/discriminator.
- В struct declaration нет явного deny_unknown_fields или иной явно объявленной политики unknown fields.

## 8. DERIVED

- По видимой декларации текущая структура явно запрашивает Serde Serialize и Deserialize derives.
- Явные field-level изменения имени, пропуска, aliasing, flattening, custom with-handler или явные default attributes в bounded declaration отсутствуют.
- Нельзя превращать 14 Rust Option<T> полей в безусловное утверждение об исторической JSON omission/null совместимости: такой вывод выходит за scope данного type-only audit.
- Наличие полей с именами version не делает структуру tagged schema без явного serde tag/discriminator declaration.

## 9. UNKNOWN / NOT ESTABLISHED

В этом scope не устанавливаются:
- backward/forward compatibility с ранее записанными JSON payloads;
- поведение Deserialize для отсутствующих полей, явного null и неизвестных полей за пределами выводов, которые прямо следуют из показанных атрибутов;
- custom Serialize/Deserialize implementations, если они объявлены отдельно;
- фактическая сериализация/десериализация в runtime и serde round-trip;
- wire schema evolution, consumer expectations и downstream report compatibility;
- разрешение типа Value через import/type alias, поскольку imports и другие типы не читались;
- любые downstream consumers/lifetimes.

Derive alone не доказывает историческую wire compatibility. Тесты, fixtures и сериализационные round-trips не запускались.

## 10. Запрещённые действия не выполнялись

- Не читались другие типы, impl, custom serializers/deserializers, helpers, visitors, callers или consumers.
- Не выполнялся search/grep/rg по исходникам.
- Не открывались §10.26 или соседние секции матрицы.
- Не переоткрывались parser spill и диапазон :286–:336.
- Не выполнялся materializer search.
- Не выполнялись tests, fixtures, build, benchmark, DB/SQL, runtime/startup/HTTP/service/network действия.
- Не изменялся target source file; создан только назначенный audit note.

P0 IN_PROGRESS; G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity OPEN/BLOCKED; G11 NOT RUN; truth_claim=false; authoritative=false; ExecCtl sole authority.
