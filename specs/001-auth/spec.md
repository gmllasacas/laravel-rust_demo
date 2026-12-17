# Spec 001: Simple Authentication

## Overview
Provide session-based authentication so users can register, log in, log out, and access protected application routes.

## User Stories
- **US-1.1 (Register):** As a visitor, I can create an account with name, email, and password so I can manage my own tasks.
- **US-1.2 (Login):** As a registered user, I can log in with email and password to start an authenticated session.
- **US-1.3 (Logout):** As a logged-in user, I can log out to end my session.
- **US-1.4 (Route Protection):** As the system, I must block unauthenticated access to `/tasks` and redirect visitors to `/login`.

## Functional Requirements
- **FR-1:** Registration requires `name`, unique `email`, and `password` (with confirmation), hashing passwords before storage.
- **FR-2:** Login validates `email` and `password` against stored credentials and regenerates the session on success.
- **FR-3:** Authenticated users visiting `/login` or `/register` are redirected to `/tasks`.
- **FR-4:** Unauthenticated users visiting `/tasks` (or any `/tasks/*` endpoint) are redirected to `/login` (or receive `401` for non-Inertia/API requests).
- **FR-5:** Logout invalidates the current session and redirects to `/login`.

## Acceptance Criteria
1. **Valid Registration:**
   - Given a visitor on `/register`
   - When they submit a valid name, unused email, and matching password
   - Then a user record is created, they are logged in, and redirected to `/tasks`.
2. **Duplicate Email:**
   - Given an existing user email
   - When a visitor registers with that email
   - Then registration fails with a validation error on `email`.
3. **Valid Login:**
   - Given a registered user on `/login`
   - When they submit valid credentials
   - Then their session is established and they are redirected to `/tasks`.
4. **Invalid Login:**
   - Given a visitor on `/login`
   - When they submit a wrong password or unknown email
   - Then login fails with a generic credentials error without revealing whether the email exists.
5. **Protected Route Guard:**
   - Given an unauthenticated visitor
   - When they request `GET /tasks`
   - Then they are redirected to `/login`.
6. **Logout:**
   - Given an authenticated user
   - When they submit `POST /logout`
   - Then their session is invalidated and subsequent `GET /tasks` requests redirect to `/login`.
