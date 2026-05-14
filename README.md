# Economy Simulation

Браузерная экономико-политическая симуляция с движком на Rust (bevy_ecs) и фронтендом на React/TypeScript.

## Архитектура

```
┌──────────────────────────────────────────────────────────┐
│                    React Frontend                        │
│  ┌──────────┬─────────────────┬────────────┬──────────┐  │
│  │  TopBar  │  Interactive    │   Right    │          │  │
│  │          │     Map         │  Panel     │          │  │
│  │  Left    │  (Canvas 2D)   │  Inspector │          │  │
│  │ Sidebar  │                │            │          │  │
│  │          │                │            │          │  │
│  ├──────────┴─────────────────┴────────────┤          │  │
│  │           Bottom Panel                  │          │  │
│  │  Timeline | Events | Charts | Markets   │          │  │
│  └─────────────────────────────────────────┘          │  │
└───────────────────────┬──────────────────────────────────┘
                        │ WASM Bridge
┌───────────────────────┴──────────────────────────────────┐
│              Rust Simulation Engine                       │
│  ┌─────────────────────────────────────────────────────┐ │
│  │ sim_core: Types, Tick, Config, Registries           │ │
│  │ sim_ecs: ECS Components, Intents, Markers           │ │
│  │ sim_economy: Demand, Production, Markets, Pricing   │ │
│  │ sim_population: Needs, Migration, Labor             │ │
│  │ sim_logistics: Routing, Shipments, Capacity         │ │
│  │ sim_government: Budget, Taxes, Subsidies            │ │
│  │ sim_politics: Opinion, Parties, Protests, Elections │ │
│  │ sim_law: Laws, Enforcement, Modifiers               │ │
│  │ sim_military: War, Combat, Mobilization, Supply     │ │
│  │ sim_finance: Banking, Contracts, Player Finance     │ │
│  │ sim_events: Event Log, Event Types                  │ │
│  │ sim_rules: Rule Engine, Triggers, Effects           │ │
│  │ sim_analytics: Metrics, Tick Snapshots              │ │
│  │ sim_wasm: WASM Bridge, World View Builder           │ │
│  │ shared_dto: Frontend-compatible Data Types          │ │
│  └─────────────────────────────────────────────────────┘ │
└──────────────────────────────────────────────────────────┘
```

## Системы симуляции (Tick Pipeline)

Каждый тик (= 1 неделя игрового времени) выполняет:

**Фаза A — Генерация намерений:**
1. Обновление потребностей населения
2. Генерация спроса домохозяйств
3. Генерация спроса компаний
4. Планирование производства
5. Рынок труда

**Фаза B — Разрешение:**
6. Выполнение производства
7. Обновление предложения рынков
8. Клиринг рынков (маркет-клиринг)
9. Обновление цен

**Финансы и налоги:**
10. Банковская система
11. Исполнение контрактов
12. Сбор налогов
13. Бюджет государства
14. Субсидии

**Политика и общество:**
15. Политические настроения
16. Поддержка партий
17. Протесты
18. Выборы
19. Риск переворота

**Право и военное дело:**
20. Применение законов
21. Оценка желания войны
22. Мобилизация
23. Боевые действия
24. Снабжение армии

**Завершение тика:**
25. Логистика
26. Миграция
27. Банкротства
28. Создание компаний
29. Аналитика
30. Движок правил

## Быстрый старт

### Rust (движок симуляции)

```bash
cargo build --workspace
cargo test --workspace
```

### WASM

```bash
cd crates/sim_wasm
wasm-pack build --target web
```

### Frontend

```bash
cd apps/game_client
npm install
npm run dev     # Запуск dev-сервера
npm run build   # Продакшн-сборка
```

## Стек технологий

- **Rust** — ядро симуляции
- **bevy_ecs** — Entity Component System
- **wasm-bindgen** — WASM мост
- **React 19** + **TypeScript** — фронтенд
- **Vite** — сборщик фронтенда
- **Canvas 2D** — интерактивная карта

## Базовый контент

Включённые страны: Northland (демократия), Southland (авторитарный), Eastland (демократия)

Продукты: Wheat, Rice, Bread, Steel, Iron Ore, Oil, Lumber, Medicine, Weapons, Electronics, Cement, Fuel

Рецепты: Wheat Farm, Bread Bakery, Steel Mill, Weapons Factory, Oil Refinery
