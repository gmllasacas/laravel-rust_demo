# Contract 002: Tasks Schema, Routes & Inertia Props

## 1. SQLite Database Schema

### `tasks` Table
| Column | Type | Constraints | Notes |
| --- | --- | --- | --- |
| `id` | `INTEGER` | `PRIMARY KEY AUTOINCREMENT` | |
| `user_id` | `INTEGER` | `NOT NULL, FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE` | Indexed (`idx_tasks_user_id`) |
| `title` | `TEXT` | `NOT NULL` | 1..255 chars |
| `notes` | `TEXT` | `NULL` | Max 2000 chars |
| `is_completed` | `INTEGER` (bool) | `NOT NULL DEFAULT 0` | `0 = active`, `1 = completed` |
| `created_at` | `DATETIME` | `NOT NULL` | |
| `updated_at` | `DATETIME` | `NOT NULL` | |

---

## 2. HTTP Routes (Session Auth Middleware)

| Method | Path | Purpose | Request Payload | Response |
| --- | --- | --- | --- | --- |
| `GET` | `/` | Entry | - | Redirect to `/tasks` (auth) or `/login` (guest) |
| `GET` | `/tasks` | List tasks | Query: `?filter=all\|active\|completed` | Inertia `Tasks/Index` |
| `POST` | `/tasks` | Create task | `{ title: string, notes?: string \| null }` | Redirect `/tasks` (303) or validation errors |
| `PATCH` | `/tasks/{id}` | Update / toggle | `{ title?: string, notes?: string \| null, is_completed?: boolean }` | Redirect `/tasks` (303) or validation/auth errors |
| `DELETE` | `/tasks/{id}` | Delete task | - | Redirect `/tasks` (303) or auth error |

---

## 3. Inertia Page Contract (`Tasks/Index` in React)

### Props Passed from Rust Handler
```ts
export interface TaskDto {
  id: number;
  title: string;
  notes: string | null;
  is_completed: boolean;
  created_at: string;
  updated_at: string;
}

export type TaskFilter = 'all' | 'active' | 'completed';

export interface TasksIndexProps {
  auth: {
    user: {
      id: number;
      name: string;
      email: string;
    };
  };
  tasks: TaskDto[];
  filter: TaskFilter;
  counts: {
    all: number;
    active: number;
    completed: number;
  };
}
```

### Validation Rules
- `title`: required when creating, or when present in `PATCH`; trimmed; length `1..=255`.
- `notes`: optional; if present, length `0..=2000`; empty string normalized to `null`.
- `is_completed`: boolean when present in `PATCH`.
- `filter` query param: defaults to `'all'` if omitted or unrecognized.
