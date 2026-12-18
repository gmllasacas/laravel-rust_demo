# Tasks Checklist: Laravel Rust Auth + Tasks CRUD

## Phase 0: R&D & Spec Initialization
**Suggested Branch:** `phase/0-init` | **Issues:** `Chore-0`

- [x] Research Laravel Rust framework architecture (Tokio + Axum + Inertia.js + SQLite)
- [x] Define project constitution in `BASE.md`
- [x] Write Auth spec and contract (`specs/001-auth/spec.md`, `specs/001-auth/contract.md`)
- [x] Write Tasks CRUD spec and contract (`specs/002-tasks-crud/spec.md`, `specs/002-tasks-crud/contract.md`)
- [x] Organize phased tasks and GitHub issues backlog (`specs/tasks.md`, `specs/issues.md`)
- [x] Initialize Git repository and GitHub Project board (manual)

## Phase 1: Project Scaffold & SQLite Setup
**Suggested Branch:** `phase/1-scaffold` | **Issues:** `Chore-1`

- [x] Scaffold Laravel Rust project with React + Inertia (`laravel new ... --rust`)
- [x] Configure SQLite database connection in `.env` and create the local SQLite file
- [x] Run initial framework migrations (`users`, sessions) and verify app boots

## Phase 2: Simple Authentication
**Suggested Branch:** `phase/2-auth` | **Issues:** `US-1.1`, `US-1.2`, `US-1.3`, `US-1.4`

- [x] **US-1.1:** Verify built-in Register route (`GET/POST /register`), React page, and tests
- [x] **US-1.2:** Verify built-in Login route (`GET/POST /login`), React page, and tests
- [x] **US-1.3:** Verify Logout route (`POST /logout`), layout logout button, and session invalidation test
- [x] **US-1.4:** Configure `/` and guest/auth redirects (`/login` <-> `/tasks`) and route guard tests

## Phase 3: Tasks CRUD
**Suggested Branch:** `phase/3-tasks-crud` | **Issues:** `US-2.1`, `US-2.2`, `US-2.3`, `US-2.4`, `US-2.5`

- [x] **US-2.1 (List & Filter):**
  - [x] Create `tasks` SQLite migration (`user_id` FK + index) and `Task` model (`specs/002-tasks-crud/contract.md`)
  - [x] Implement `GET /tasks` with `filter` (`all`, `active`, `completed`), `counts`, and user scoping
  - [x] Build `Tasks/Index.tsx` matching `TasksIndexProps` with filter tabs and counts
  - [x] Write and pass scoped listing & filter tests
- [x] **US-2.2 (Create):**
  - [x] Implement `POST /tasks` with validation and `user_id` assignment
  - [x] Add create-task form in `Tasks/Index.tsx` with inline server validation errors
  - [x] Write and pass creation & validation failure tests
- [x] **US-2.3 (Update):**
  - [x] Implement `PATCH /tasks/{id}` for `title`/`notes` with ownership check
  - [x] Add inline edit UI (`title`/`notes`) in `Tasks/Index.tsx`
  - [x] Write and pass update & cross-user isolation tests
- [x] **US-2.4 (Toggle Complete):**
  - [x] Support partial `{ is_completed }` update in `PATCH /tasks/{id}` with ownership check
  - [x] Add one-click toggle control on each task row in `Tasks/Index.tsx`
  - [x] Write and pass toggle & ownership tests
- [x] **US-2.5 (Delete):**
  - [x] Implement `DELETE /tasks/{id}` with ownership check
  - [x] Add delete button on each task row in `Tasks/Index.tsx`
  - [x] Write and pass deletion & cross-user isolation tests

## Phase 4: End-to-End Verification
**Suggested Branch:** `phase/4-verification` | **Issues:** `Chore-2`

- [x] Run full test suite (`cargo test`) and verify all Auth + Tasks acceptance criteria pass
- [x] Verify production frontend build (`npm run build`) and smoke-test the running app
- [x] Verify the CI pipeline
- [x] Add and verify docker support
