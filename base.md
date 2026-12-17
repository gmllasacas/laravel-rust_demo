# Laravel Rust Demo - Project Constitution

## 1. Purpose
A full-stack demo built with **Laravel Rust** using Spec-Driven Development (SDD) to demonstrate:
- Session-based authentication (register, login, logout, protected routes)
- A user-scoped **Tasks** CRUD resource

## 2. Tech Stack & Boundaries
- **Backend Framework:** Laravel Rust (Tokio + Axum)
- **Frontend:** Inertia.js with **React** + Tailwind CSS
- **Database:** **SQLite** (local file database, zero external setup)
- **Auth Model:** Built-in Laravel Rust session-based authentication

## 3. Core Engineering Rules
1. **Spec First:** `BASE.md` and `specs/` are the source of truth. Update specs before changing behavior or contracts.
2. **Strict Ownership:** Every task belongs to a single `user_id`. Users may only read, create, update, toggle, or delete their own tasks.
3. **Server-Side Validation:** All input validation and authorization checks live in Rust handlers/requests. Frontend validation is UX-only.
4. **Typed Contracts:** Inertia page props and form payloads must match `specs/002-tasks-crud/contract.md`.
5. **Verified by Tests:** No feature is complete until automated tests verify every acceptance criterion in its `spec.md`.

## 4. Non-Goals (Out of Scope)
- Role-based access control (RBAC) or admin panels
- Email verification, password reset flows, or OAuth/social login
- Task sharing, teams, tags, due dates, or file attachments
- External API tokens (Sanctum/JWT) - session auth only
