# Spec 002: Tasks CRUD

## Overview
Authenticated users can create, view, filter, update, toggle completion on, and delete their own tasks.

## User Stories
- **US-2.1 (List & Filter):** As an authenticated user, I see my tasks ordered newest first, and can filter by `all`, `active`, or `completed`.
- **US-2.2 (Create):** As an authenticated user, I can create a task with a required `title` and optional `notes`.
- **US-2.3 (Update):** As an authenticated user, I can edit a task's `title` and `notes`.
- **US-2.4 (Toggle Complete):** As an authenticated user, I can toggle a task between active and completed in one action.
- **US-2.5 (Delete):** As an authenticated user, I can delete one of my tasks.

## Functional Requirements
- **FR-1:** All `/tasks` routes require an authenticated session.
- **FR-2:** `GET /tasks` returns only tasks where `task.user_id == current_user.id`.
- **FR-3:** `POST /tasks` validates `title` (required, trimmed, 1..255 chars) and `notes` (optional, max 2000 chars), sets `user_id` from the session user, and defaults `is_completed = false`.
- **FR-4:** `PATCH /tasks/{id}` updates `title`, `notes`, and/or `is_completed` only if `task.user_id == current_user.id`.
- **FR-5:** `DELETE /tasks/{id}` removes the task only if `task.user_id == current_user.id`.
- **FR-6:** Any update or delete attempt by a non-owner returns `403` (or `404` if not found) and leaves the record unchanged.

## Acceptance Criteria
1. **Scoped Listing:**
   - Given User A has 2 tasks and User B has 1 task
   - When User A visits `GET /tasks`
   - Then only User A's 2 tasks are returned.
2. **Filter Tasks:**
   - Given User A has 1 active task and 1 completed task
   - When User A visits `GET /tasks?filter=completed`
   - Then only the completed task is returned.
3. **Create Task:**
   - Given an authenticated user
   - When they submit `POST /tasks` with `{ "title": "Buy milk", "notes": "2%" }`
   - Then the task is saved with `is_completed = false` and appears in their list.
4. **Validation Failure:**
   - Given an authenticated user
   - When they submit `POST /tasks` with an empty `title`
   - Then no task is created and a validation error is returned for `title`.
5. **Update & Toggle:**
   - Given User A owns Task 1 (`is_completed = false`)
   - When User A sends `PATCH /tasks/1` with `{ "is_completed": true }`
   - Then Task 1 is persisted as `is_completed = true`.
6. **Delete Task:**
   - Given User A owns Task 1
   - When User A sends `DELETE /tasks/1`
   - Then Task 1 is removed from SQLite.
7. **Cross-User Isolation:**
   - Given User B owns Task 2
   - When User A sends `PATCH /tasks/2` or `DELETE /tasks/2`
   - Then the request is rejected (`403` or `404`) and Task 2 remains unchanged.
