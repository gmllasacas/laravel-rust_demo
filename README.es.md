# Laravel Rust Demo - Autenticación y CRUD de Tareas

[English](README.md) | [Español](README.es.md)

![Laravel Rust](https://img.shields.io/badge/Laravel_for_Rust-0.4-FF2D20?style=flat&logo=laravel&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-1.99%2B-000000?style=flat&logo=rust&logoColor=white)
![React](https://img.shields.io/badge/React-19-20232A?style=flat&logo=react&logoColor=61DAFB)
![Inertia.js](https://img.shields.io/badge/Inertia.js-v3-9553E9?style=flat&logo=inertia&logoColor=white)
![SQLite](https://img.shields.io/badge/SQLite-Database-003B57?style=flat&logo=sqlite&logoColor=white)
![Tailwind CSS](https://img.shields.io/badge/Tailwind_CSS-v4-06B6D4?style=flat&logo=tailwindcss&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-green?style=flat)

## Descripción del Proyecto

Demo full-stack con **Laravel for Rust** construido siguiendo **Spec-Driven Development (SDD)**. Implementa autenticación basada en sesiones y un CRUD de **Tareas** por usuario usando **SQLite**, **Inertia.js**, **React**, **TypeScript** y **Tailwind CSS**.

### Funcionalidades Implementadas
- **Autenticación (`specs/001-auth/`):** Registro (`POST /register`), inicio de sesión con límite de intentos y "recordarme" (`POST /login`), cierre de sesión con limpieza de historial (`POST /logout`), y protección de rutas (`/` -> `/login` o `/tasks`).
- **CRUD de Tareas (`specs/002-tasks-crud/`):**
  - Listado de tareas por usuario ordenadas de más reciente a más antigua con filtros `All`, `Active` y `Completed` y contadores (`GET /tasks`).
  - Creación de tareas con `title` y `notes` opcional (`POST /tasks`).
  - Edición en línea de `title` y `notes` (`PATCH /tasks/{task}`).
  - Cambio de estado completado/activo con un clic (`PATCH /tasks/{task}`).
  - Eliminación de tareas (`DELETE /tasks/{task}`).
  - Autorización por política (`TaskPolicy`) para aislar los registros de cada usuario.

---

## Diagrama de Arquitectura

```mermaid
flowchart LR
    Browser["Navegador (React + Inertia v3 + Tailwind v4)"]
    Router["Router Axum / Laravel"]
    GuestMW["RedirectIfAuthenticated"]
    AuthMW["Authenticate"]
    InertiaMW["HandleInertiaRequests (auth.user + flash)"]
    AuthHandler["Handlers de Auth (register, login, logout, home)"]
    TasksHandler["Handlers de Tareas (index, store, update, destroy)"]
    Policy["TaskPolicy (control de propietario)"]
    Models["Modelos Tipados (User, Task)"]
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

## Estructura Spec-Driven Development

- [BASE.md](BASE.md) - Constitución del proyecto, límites del stack y reglas de ingeniería
- [specs/001-auth/spec.md](specs/001-auth/spec.md) y [specs/001-auth/contract.md](specs/001-auth/contract.md) - Requisitos de auth, esquema `users`, rutas y props compartidas de Inertia
- [specs/002-tasks-crud/spec.md](specs/002-tasks-crud/spec.md) y [specs/002-tasks-crud/contract.md](specs/002-tasks-crud/contract.md) - Requisitos del CRUD de tareas, esquema `tasks`, rutas y `TasksIndexProps`
- [specs/tasks.md](specs/tasks.md) - Lista de tareas por fases

---

## Inicio Rápido

### Opción 1: Docker (Un Solo Comando)
Ejecuta todo el stack (migraciones + servidor Rust + assets React compilados + volumen persistente de SQLite) con un solo comando:
```powershell
docker compose up --build
```
Abre `http://localhost:8000` en tu navegador.

### Opción 2: Desarrollo Local

#### Requisitos Previos
- Rust `1.99+` (mediante `rustup`)
- Node.js `22+` / `24+` y `npm`
- Laravel CLI (`laravel`)

#### Ejecución Local
```powershell
cp .env.example .env
# Configurar DB_CONNECTION=sqlite y DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
npm install
laravel migrate
laravel dev
```
Abre `http://localhost:8000` en tu navegador.

---

## Verificación y Pruebas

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

## Licencia

Publicado bajo la [licencia MIT](https://opensource.org/licenses/MIT).
