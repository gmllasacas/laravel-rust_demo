# Contract 001: Auth Schema, Routes & Shared Inertia Props

## 1. SQLite Database Schema

### `users` Table (Built-in)
| Column | Type | Constraints | Notes |
| --- | --- | --- | --- |
| `id` | `INTEGER` | `PRIMARY KEY AUTOINCREMENT` | |
| `name` | `TEXT` | `NOT NULL` | |
| `email` | `TEXT` | `NOT NULL UNIQUE` | Indexed |
| `password` | `TEXT` | `NOT NULL` | Hashed |
| `created_at` | `DATETIME` | `NOT NULL` | |
| `updated_at` | `DATETIME` | `NOT NULL` | |

---

## 2. HTTP Routes

| Method | Path | Middleware | Purpose | Request Payload | Response |
| --- | --- | --- | --- | --- | --- |
| `GET` | `/register` | Guest | Show register page | - | Inertia `Auth/Register` (or redirect `/tasks` if auth) |
| `POST` | `/register` | Guest | Create user & log in | `{ name: string, email: string, password: string, password_confirmation: string }` | Redirect `/tasks` (303) or validation errors |
| `GET` | `/login` | Guest | Show login page | - | Inertia `Auth/Login` (or redirect `/tasks` if auth) |
| `POST` | `/login` | Guest | Authenticate session | `{ email: string, password: string, remember?: boolean }` | Redirect `/tasks` (303) or validation error |
| `POST` | `/logout` | Auth | Destroy session | - | Redirect `/login` (303) |

---

## 3. Shared Inertia Props Contract

```ts
export interface AuthUser {
  id: number;
  name: string;
  email: string;
}

export interface SharedAuthProps {
  auth: {
    user: AuthUser | null;
  };
}
```

### Validation Rules
- `name`: required on register, trimmed, `1..=255` chars.
- `email`: required, valid email format, unique in `users` on register.
- `password`: required, minimum 8 chars, must match `password_confirmation` on register.
- Failed login returns a generic error on `email` (e.g. `"These credentials do not match our records."`) without revealing whether the email exists.
