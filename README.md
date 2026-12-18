# Laravel Rust Demo - Auth & Tasks CRUD

[English](README.md) | [Español](README.es.md)

![Laravel Rust](https://img.shields.io/badge/Laravel_for_Rust-0.4-FF2D20?style=flat&logo=laravel&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-1.99%2B-000000?style=flat&logo=rust&logoColor=white)
![React](https://img.shields.io/badge/React-19-20232A?style=flat&logo=react&logoColor=61DAFB)
![Inertia.js](https://img.shields.io/badge/Inertia.js-v3-9553E9?style=flat&logo=inertia&logoColor=white)
![SQLite](https://img.shields.io/badge/SQLite-Database-003B57?style=flat&logo=sqlite&logoColor=white)
![Tailwind CSS](https://img.shields.io/badge/Tailwind_CSS-v4-06B6D4?style=flat&logo=tailwindcss&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-green?style=flat)

## Project Description

A full-stack **Laravel for Rust** demo built using **Spec-Driven Development (SDD)**. It demonstrates session-based authentication and a user-scoped **Tasks** CRUD application backed by **SQLite** and rendered with **Inertia.js + React + TypeScript + Tailwind CSS**.

### Implemented Features
- **Authentication (`specs/001-auth/`):** Registration (`POST /register`), login with throttling and remember-me (`POST /login`), logout with history clearing (`POST /logout`), and guest/auth route guards (`/` -> `/login` or `/tasks`).
- **Tasks CRUD (`specs/002-tasks-crud/`):**
  - List user-scoped tasks ordered newest first with `All`, `Active`, and `Completed` filter counts (`GET /tasks`).
  - Create tasks with `title` and optional `notes` (`POST /tasks`).
  - Inline edit `title` and `notes` (`PATCH /tasks/{task}`).
  - One-click completion toggle (`PATCH /tasks/{task}`).
  - Delete tasks (`DELETE /tasks/{task}`).
  - Policy-enforced ownership (`TaskPolicy`) preventing cross-user access.

---

## Architecture Diagram

```mermaid
flowchart LR
    Browser["Browser (React + Inertia v3 + Tailwind v4)"]
    Router["Axum / Laravel Router"]
    GuestMW["RedirectIfAuthenticated"]
    AuthMW["Authenticate"]
    InertiaMW["HandleInertiaRequests (auth.user + flash)"]
    AuthHandler["Auth Handlers (register, login, logout, home)"]
    TasksHandler["Tasks Handlers (index, store, update, destroy)"]
    Policy["TaskPolicy (owner check)"]
    Models["Typed Models (User, Task)"]
    SQLite[("SQLite (storage/app/database.sqlite)")]

    Browser <-->|"HTTP / Inertia JSON"| Router
    Router --> InertiaMW
    InertiaMW --> GuestMW --> AuthHandler
    InertiaMW --> AuthMW --> AuthHandler
    InertiaMW --> AuthMW --> TasksHandler
    TasksHandler --> Policy
    AuthHandler --> Models
    TasksHandler --> Models
    Models <--> SQLite
```

---

## Spec-Driven Development Layout

- [BASE.md](BASE.md) - Project constitution, stack boundaries, and engineering rules
- [specs/001-auth/spec.md](specs/001-auth/spec.md) & [specs/001-auth/contract.md](specs/001-auth/contract.md) - Auth requirements, `users` schema, routes, and shared Inertia props
- [specs/002-tasks-crud/spec.md](specs/002-tasks-crud/spec.md) & [specs/002-tasks-crud/contract.md](specs/002-tasks-crud/contract.md) - Tasks CRUD requirements, `tasks` schema, routes, and `TasksIndexProps`
- [specs/tasks.md](specs/tasks.md) - Phased implementation checklist

---

## Getting Started

### Option 1: Docker (Single Command)
Run the full stack (migrations + Rust server + prebuilt React assets + persistent SQLite volume) with one command:
```powershell
docker compose up --build
```
Open `http://localhost:8000` in your browser.

### Option 2: Local Development

#### Prerequisites
- Rust `1.99+` (via `rustup`)
- Node.js `22+` / `24+` and `npm`
- Laravel CLI (`laravel`)

#### Run Locally
```powershell
cp .env.example .env
# Configure DB_CONNECTION=sqlite and DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
npm install
laravel migrate
laravel dev
```
Open `http://localhost:8000` in your browser.

---

## Verification & Quality Checks

```powershell
# Rust
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# Frontend
npm run types:check
npm run check
npm run build
```

## License

Open-sourced under the [MIT license](https://opensource.org/licenses/MIT).
