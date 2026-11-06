#分析报告: цикл памяти Amai — запись → provenance → поиск → усиление → ослабление → консолидация → забывание (2026-11-06, без БД)

Анализ чисто статический: никаких прогонов в боевую БД `agent_memory_index`, никаких `proof_*.sh`/`test_isolated.sh`. Все выводы подтверждены чтением кода и greps; каждый пункт указывает точный файл:строку.

## 1. Замкнутость цикла (AGENTS.md §1a) — подтверждена, есть 3 разрыва

### 1.1 Запись + хранение с provenance — ЗАКРЫТО
- `src/postgres/postgres_memory_runtime.rs` `create_memory_item` (:1528): raw-событие + provenance + outbox в одной транзакции (тесты :1715/:1877/:2032 доказывают откат), временные границы valid_from/valid_to, conflict-проверка (:1584).
- `create_memory_card` (:997): provenance + policy scope (:1029/:1053).
- Search фильтрует по provenance: `memory_item` выдаётся только с `memory_provenance_id` или derivation_kind из доверенных (`raw_capture/import/verified_write_back/operator_write`) — `postgres_search_runtime.rs:1166-1169`.

### 1.2 Поиск: evidence ladder + abstention — ЗАКРЫТО
- Cards: WHERE исключает `truth_state ('superseded','retracted')` и `status ('superseded','archived')` (:604-605), ORDER BY — CASE-лестница truth_state (current 4 → retracted 0), verification_state (verified 4 → quarantined -1), status (:659-690), затем `ts_rank_cd`, затем `mc.strength DESC` (:731).
- Items: WHERE `consolidation_status NOT IN ('pruned','compacted')` (:1162) + truth_state-фильтр (:1159); ranking только `ts_rank` (:1211) — **без CASE-лестницы** (разрыв Р2).
- Семантический слой: `config/memory_retrieval.toml` (`minimum_semantic_similarity=0.80`, `semantic_preferred_fraction=0.33`) реально consumed: валидация `src/memory_vectors.rs:22-40`, слоты fraction `src/mcp.rs:4946-4949`, порог `:5032`, fusion `merge_recall_candidates` :5070-5078. Semantic card перед выдачей сверяется с PG: `status active` + `truth_state current` (:5056-5057) — векторный слой не может проталкивать устаревшую истину.
- Abstention: `src/retrieval/retrieval_router_semantic.inc` `apply_semantic_relevance_guard` (:620-662): identifier-query (:664-676) требует exact match (:678-689); иначе при отсутствии lexical-сигнала требуется overlap терминов ≥3 chars (:691-735); `abstained` (:642-643), причины `semantic_identifier_query_missing_exact_match` (:653) / `semantic_hits_missing_query_overlap` (:655). surfaced в decision trace (:289, :514), `onboarding.rs:11550`, `src/bin/memory.rs:1070-1090`.

### 1.3 Использование усиливает — ЗАКРЫТО (но усиление не влияет на ranking items)
- Touch при поиске: cards `retrieval_context_pack_prepare_scope.inc:402` → `touch_memory_cards_access` (`postgres_memory_runtime.rs:1353`), сила насыщается `LEAST(1.0, strength + (1.0-strength)*0.25)` (:1363-1364); items `:514` → `touch_memory_items_access` (:1375) ставит `last_accessed_at=now()`.
- MCP recall: `src/mcp.rs:5084` после fusion; consolidator :623 при слиянии.
- CLI `memory touch-access` тоже wired (`main.rs:3191-300`) — живой путь, не мёртвая ветка.

### 1.4 Время ослабляет — ЗАКРЫТО для обоих носителей
- Items: `src/memory_item_freshness.rs:187` decay-pass — `freshness_score * power(...)` по half-life из `config/memory_item_freshness.toml` (standard 90d, aggressive 30d), `minimum_freshness_score`, переход в `pending_review` при пороге 0.05 (:221), запись `freshness_score` (:279-287), audit `freshness_decay`.
- Cards: `src/consolidator.rs` `decay_memory_cards_sql` (:90) `strength * power(0.5, elapsed/86400/HALF_LIFE_DAYS)`.
- Фондовый цикл подтверждён: `src/observe/observe_server_runtime.rs` `persist_periodic_memory_consolidation` (:22): freshness decay (:25) → consolidation (:39) → task hygiene (:42) → episode summarization (:54); интервал `schedule.memory_consolidation_interval_seconds=3600` (`config/maintenance.toml:5`, job в `src/maintenance.rs:638/:1530`). (Ранее ошибочный вывод «decay только CLI» исправлен — decay в фоне есть.)
- Все ключи `config/memory_item_freshness.toml` consumed и валидированы (`memory_item_freshness.rs:29-114`); мёртвых ключей нет.

### 1.5 Консолидация — ЗАКРЫТО
- Cards: dedup → `supersede_memory_card` (:151) с back-reference; архивация слабых (strength<0.05 и age>180d, :162-166); защита `derivation_kind NOT IN ('raw_capture','operator_write','verified_write_back')` (:115/:165/:337-340); вставка синтезированных карточек (:230-300).
- Items: дедуп + синтез `src/auto_memory_synthesizer.rs` `run_auto_extract` (:77) читает raw/auto_extract с truth_state не superseded/conflicted/retracted/archived/quarantined (:55-57) → делегирует `src/episode_summarizer.rs` (`run_episode_summarization` :221, config-driven `config/memory_summarization.toml` :16); суммаризация отзывает raw-события `truth_state='retracted'` (`episode_summarizer.rs:1771`) — raw-событие не дублирует истину в выдаче.
- CLI: `memory consolidate` → `forgetting::run_consolidation` (`main.rs:3100`); `memory consolidate-cards` → `consolidator::run_consolidation_pass` (:3113).

### 1.6 Управляемое забывание — ЗАКРЫТО (visibility-forgetting, не физическое удаление)
- `src/forgetting.rs` `run_forgetting_job` (:1528): DeDuplication/Compaction → `dedup_identical_items`; Summarization → episode_summarizer (:1545); Pruning → TTL (:1550, SQL :29 — `consolidation_status='pruned'`) + low-utility ephemeral (SQL :48: `utility_score<` порог, `freshness_score<0.3`); ColdArchive (:1564, SQL :78 — `consolidation_status='archived'`, `retention_class='archive'`, `freshness_score<0.1`, `last_accessed_at` старше порога); Revalidation (:1568, SQL :119 → `pending_review`).
- Safety invariant (:1524/:1593): `raw_capture/operator_write/verified_write_back`, durable/legal_hold, `retain_forever` никогда не.prune; `count_immutable_protected_sql` (:103) — защищённые никогда не decay (eligibility config :114 «protected retention classes cannot be freshness-decay eligible»).
- Аудит: `forgetting_audit_log` c CHECK-actions (`sql/001_memory_item_freshness.sql`): prune_ttl_expired, prune_low_utility, archive_cold_tier, revalidate_stale, dedup_compacted, freshness_decay. CLI `prune/archive-cold/revalidate/touch-access` wired (`main.rs:3143-3191`), `persist_audit_log` (:3150+).
- Закрытая петля: «pruned/compacted» исключаются из search WHERE (:1162) — забывание реально влияет на выдачу. Физический DELETE отсутствует: PG остаётся source-of-truth (cold-tier), это осознанный design, не разрыв; но см. Р4.

## 2. РАЗРЫВЫ цикла (подтверждённые)

- **Р1. Ослабление временем не влияет на порядок выдачи memory_items.** `freshness_score` не участвует в ranking items (`grep -c freshness_score postgres_search_runtime.rs` = 0; items rank = ts_rank, :1211). Decay влияет только на пороги forgetting/consolidation и `pending_review`. Для cards ослабление влияет на выдачу лишь как *последний* tie-breaker `strength DESC` (:731) после CASE-лестницы — старая current-карточка всё равно выше новой unverified. Ослабление «забывает», но не «переставляет» items.
- **Р2. Усиление не поднимает items в выдаче.** `utility_score` читается (:37) и пишется (:1839/:1902/:1946) но **нигде не обновляется при touch** (touch ставит только `last_accessed_at`). Значит «использование усиливает» для items влияет на forgetting-порог (`utility_score<` в prune) но не на порядок, и prune low-utility никогда не само-залечивается через использование — ephemeral summary с высокой утилитой всё равно уходит при устаревании static utility_score.
- **Р3. Хардкод параметров card-ослабления.** `HALF_LIFE_DAYS=90.0`, `ARCHIVE_STRENGTH_THRESHOLD=0.05`, `ARCHIVE_MIN_AGE_DAYS=180.0`, `MAX_DUPLICATES_PER_PASS=500` в `src/consolidator.rs:17-22` — нарушает anti-hardcoding standard (§7.4): аналог для items уже в `config/memory_item_freshness.toml`, карточки — нет.
- **Р4. Архивная tier не имеет финального retention-sweep.** Items после archive (`retention_class='archive'`) вне eligibility decay (`eligible_retention_classes=[standard,ephemeral]`), карточки после archive остаются строками с `status='archived'`; физическая утилизация зависит от оператора/`snapshot_retention` артефактов, не кода. Это осознанно для truth-source, но закон «управляемое забывание» без DELETE означает бессрочный рост cold-tier.
- **Р5. `pending_review` — human-in-the-loop без автоматического закрытия.** Decay/revalidate переводят в `pending_review`, search их выдаёт (не фильтруются), resolution — только оператором: CLI `memory update-card-truth-state` (`main.rs:2358` → `update_memory_card_truth_state` :1399, COALESCE-SET :1481). Без оператора осиротевшие pending_review висят в выдаче навечно (но честно ранятся низко).
- **Р6. Нет sensitivity-фильтра на retrieval memory_cards.** Конфиг `memory_summarization.toml` сам себя объявляет: «memory_cards retrieval currently has no sensitivity-level filter» (:16-комментарий). Sensitivity есть на write/scope, но поисковый слой не фильтрует по нему.

## 3. НЕНУЖНЫЕ/ЛИШНИЕ ВЕТКИ

### 3.1 Код-ветки
- Мёртвых функций в цикле памяти не найдено: `run_consolidation` (forgetting :1468), `run_consolidation_pass`, `run_forgetting_job`, все prune/archive/revalidate/dedup — wired к CLI и/или фоновому циклу; `TouchAccess` — живой CLI (:3191). `run_memory_item_freshness_decay_pass` вызывается из forgetting :1606 (sweep) и observe-цикла; других callers нет, но это единственные нужные.
- `src/artifact_cleanup.rs` — hygiene S3/локальных артефактов (job `artifact_cleanup`, maintenance :642/:1575): к циклу памяти относится только косвенно; артефакты от pruned memory_items не подметаются (нет связи item→artifact ref в forgetting). Minor, не блокер.

### 3.2 Git-ветки
- `sync-main`: ahead=0 над main — полностью слита, **ненужная**, кандидат на удаление (без решения владельца не удаляю).
- `absorbing-jasper` и `standing-smoke`: одинаковый tip `9b224890f`, **общего предка с main нет** (merge-base пуст → переписанная/несвязанная история). Две worktree-ветки с одним tip — дублирование; архивный кандидат.
- `master`: tip `e4e219b03`, unrelated lineage; cherry-pick diff vs main: 573 "+" / 9 "-" — legacy-линия, архивный кандидат.
- `local-full-state`: tip `921b882d9`, merge-base `f58e32af7`, **12 реально неслитых коммитов** (tray Wayland/X11 reliability, ksni vendoring, push guard), pushed в github — НЕ ненужная, требует решения о слиянии.
- Remote divergence: main впереди github/main на 15 коммитов (группировка); в github/main есть `68f12db4a` «Update API relay recommendation in README», которого нет в main (после rewrite README строки relay нет) — **разрыв сверки**; push запрещён целью, только отчёт.

## 4. Итог
Цикл формально замкнут по всем 7 звеньям с проверенными call-sites. Разрывы Р1–Р3 — функциональные (ослабление/усиление почти не влияют на выдачу; card-параметры хардкодом); Р4–Р6 — эксплуатационные/политические. Ненужные git-ветки: sync-main (слията), дубли absorbing-jasper/standing-smoke, legacy master. local-full-state — живая неслитая работа.
