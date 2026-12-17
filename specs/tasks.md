# Tasks Checklist: Laravel Rust Auth + Tasks CRUD

## Phase 0: R&D & Spec Initialization (`Chore-0`)
- [x] Research Laravel Rust framework architecture (Tokio + Axum + Inertia.js + SQLite)
- [x] Define project constitution in `BASE.md`
- [x] Write Auth spec and contract (`specs/001-auth/spec.md`, `specs/001-auth/contract.md`)
- [x] Write Tasks CRUD spec and contract (`specs/002-tasks-crud/spec.md`, `specs/002-tasks-crud/contract.md`)
- [x] Organize phased tasks and GitHub issues backlog (`specs/tasks.md`, `specs/issues.md`)
- [ ] Initialize Git repository and GitHub Project board (manual)

## Phase 1: Project Scaffold & SQLite Setup (`Chore-1`)
- [ ] Scaffold Laravel Rust project with React + Inertia (`laravel new ... --rust`)
- [ ] Configure SQLite database connection in `.env` and create the local SQLite file
- [ ] Run initial framework migrations (`users`, sessions) and verify app boots

## Phase 2: Auth Verification (`US-1.1` to `US-1.4`)
- [ ] **US-1.1:** Verify built-in Register route (`GET/POST /register`) and React page
- [ ] **US-1.2:** Verify built-in Login route (`GET/POST /login`) and React page
- [ ] **US-1.3:** Verify Logout route (`POST /logout`) and session invalidation
- [ ] **US-1.4:** Configure `/` and guest/auth redirects (`/login` <-> `/tasks`)
- [ ] Write and pass automated tests for all 6 auth acceptance criteria (`specs/001-auth/spec.md`)

## Phase 3: Tasks Data Layer (`US-2.1` foundation)
- [ ] Create `tasks` SQLite migration with `user_id` foreign key and index (`specs/002-tasks-crud/contract.md`)
- [ ] Create `Task` model with typed fields and user relationship/scoping
- [ ] Run migration and verify schema

## Phase 4: Tasks Backend Handlers & Authorization (`US-2.1` to `US-2.5`)
- [ ] **US-2.1:** Implement `GET /tasks` with `filter` (`all`, `active`, `completed`) and `counts`
- [ ] **US-2.2:** Implement `POST /tasks` with validation and `user_id` assignment
- [ ] **US-2.3 & US-2.4:** Implement `PATCH /tasks/{id}` with ownership check and partial update/toggle support
- [ ] **US-2.5:** Implement `DELETE /tasks/{id}` with ownership check

## Phase 5: React Inertia UI (`Tasks/Index` - `US-2.1` to `US-2.5`)
- [ ] **US-2.1:** Build `Tasks/Index.tsx` matching `TasksIndexProps` with filter tabs (`All`, `Active`, `Completed`) and counts
- [ ] **US-2.2:** Add create-task form with inline server validation errors
- [ ] **US-2.3:** Add inline edit (`title`/`notes`)
- [ ] **US-2.4:** Add toggle complete action
- [ ] **US-2.5:** Add delete action
- [ ] **US-1.3:** Add logout button in layout header

## Phase 6: End-to-End Verification (`Chore-2`)
- [ ] Write and pass automated tests for all 7 Tasks CRUD acceptance criteria (including cross-user isolation)
- [ ] Run full test suite (`cargo test`) and verify frontend build
