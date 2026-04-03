# Rust Todo Intro

## Rust Full-Stack Options

Here are practical stack paths for a Todo app, ordered from easiest learning curve to most Rust-heavy.

### 1. Rust API backend + JavaScript/TypeScript frontend
Use this when you want a realistic industry setup and faster progress.

- Backend: Axum or Actix Web
- Async runtime: Tokio
- Database: PostgreSQL or SQLite
- DB access: SQLx or Diesel
- Frontend: React, Vue, or Svelte
- Why this is good: You learn Rust on the server while keeping frontend development fast.

### 2. Rust backend + server-rendered HTML
Use this when you want to focus on backend logic and avoid frontend build complexity.

- Backend: Axum
- Templates: Askama or Tera
- Styling: plain CSS or Tailwind
- Database: SQLite or PostgreSQL
- Why this is good: Fewer moving parts, great for understanding request-response flow.

### 3. Full Rust stack with WebAssembly frontend
Use this when your goal is Rust everywhere.

- Frontend: Leptos, Dioxus, or Yew
- Backend: Axum or framework-integrated server layer
- Why this is good: Maximum Rust learning.
- Tradeoff: Tooling and debugging can be more advanced for first projects.

### 4. Rust API with HTMX frontend
Use this when you want dynamic UI without a heavy frontend framework.

- Backend: Axum
- Frontend behavior: HTMX with server-rendered partials
- Why this is good: Clean architecture, low JavaScript burden, quick iteration.

## What Rust Is Typically Used to Solve

Rust is usually chosen for problem types where speed and correctness both matter.

1. High-performance backend services
Examples: APIs, gateways, real-time services, event processors.

2. Concurrency-heavy systems
Examples: chat servers, streaming pipelines, queue workers, background job systems.

3. Reliability-critical software
Examples: financial systems, security tooling, infrastructure components where crashes are costly.

4. Systems programming
Examples: operating system tools, networking layers, storage engines, compilers.

5. Developer tools and CLIs
Examples: fast command-line apps, code analyzers, automation tools.

6. Embedded and edge software
Examples: constrained devices where memory safety is crucial.

7. WebAssembly apps
Examples: browser modules that benefit from near-native speed.
