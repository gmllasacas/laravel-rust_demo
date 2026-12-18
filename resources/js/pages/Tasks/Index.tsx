import { Form, Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import AppLayout from '../../layouts/AppLayout';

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
    tasks: TaskDto[];
    filter: TaskFilter;
    counts: {
        all: number;
        active: number;
        completed: number;
    };
}

const FILTER_TABS: Array<{ key: TaskFilter; label: string }> = [
    { key: 'all', label: 'All' },
    { key: 'active', label: 'Active' },
    { key: 'completed', label: 'Completed' },
];

export default function TasksIndex({ tasks, filter, counts }: TasksIndexProps) {
    const [editingId, setEditingId] = useState<number | null>(null);

    return (
        <AppLayout>
            <Head title="Tasks" />

            <div className="flex flex-col gap-6">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">Tasks</h1>
                        <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                            Track and organize your personal tasks.
                        </p>
                    </div>

                    <nav aria-label="Task filter" className="flex items-center gap-2">
                        {FILTER_TABS.map((tab) => {
                            const isActive = filter === tab.key;
                            const href = tab.key === 'all' ? '/tasks' : `/tasks?filter=${tab.key}`;

                            return (
                                <Link
                                    key={tab.key}
                                    href={href}
                                    preserveScroll
                                    className={`inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-sm font-medium transition ${
                                        isActive
                                            ? 'bg-[#1b1b18] text-white dark:bg-[#eeeeec] dark:text-[#1C1C1A]'
                                            : 'border border-[#e3e3e0] bg-white text-[#706f6c] hover:text-[#1b1b18] dark:border-[#3E3E3A] dark:bg-[#161615] dark:text-[#A1A09A] dark:hover:text-[#EDEDEC]'
                                    }`}
                                >
                                    <span>{tab.label}</span>
                                    <span className="text-xs opacity-75">{counts[tab.key]}</span>
                                </Link>
                            );
                        })}
                    </nav>
                </div>

                <section className="rounded-lg bg-white p-5 shadow-[inset_0px_0px_0px_1px_rgba(26,26,0,0.16)] dark:bg-[#161615] dark:shadow-[inset_0px_0px_0px_1px_#fffaed2d]">
                    <Form action="/tasks" method="post" resetOnSuccess className="flex flex-col gap-3">
                        {({ errors, processing }) => (
                            <>
                                <div className="flex flex-col gap-1">
                                    <label htmlFor="title" className="text-sm font-medium">
                                        New task
                                    </label>
                                    <input
                                        id="title"
                                        name="title"
                                        type="text"
                                        required
                                        maxLength={255}
                                        placeholder="What needs to be done?"
                                        className="rounded-md border border-[#e3e3e0] bg-transparent px-3 py-2 text-sm outline-none focus:border-[#1b1b18] dark:border-[#3E3E3A] dark:focus:border-[#EDEDEC]"
                                    />
                                    {errors.title && (
                                        <p className="text-xs text-red-600 dark:text-red-400">{errors.title}</p>
                                    )}
                                </div>

                                <div className="flex flex-col gap-1">
                                    <label htmlFor="notes" className="text-sm font-medium">
                                        Notes (optional)
                                    </label>
                                    <textarea
                                        id="notes"
                                        name="notes"
                                        rows={2}
                                        maxLength={2000}
                                        placeholder="Add any extra details..."
                                        className="rounded-md border border-[#e3e3e0] bg-transparent px-3 py-2 text-sm outline-none focus:border-[#1b1b18] dark:border-[#3E3E3A] dark:focus:border-[#EDEDEC]"
                                    />
                                    {errors.notes && (
                                        <p className="text-xs text-red-600 dark:text-red-400">{errors.notes}</p>
                                    )}
                                </div>

                                <div className="flex justify-end">
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="rounded-md bg-[#1b1b18] px-4 py-2 text-sm font-medium text-white transition hover:bg-black disabled:opacity-60 dark:bg-[#eeeeec] dark:text-[#1C1C1A] dark:hover:bg-white"
                                    >
                                        {processing ? 'Adding...' : 'Add task'}
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                </section>

                {tasks.length === 0 ? (
                    <div className="rounded-lg bg-white p-8 text-center text-sm text-[#706f6c] shadow-[inset_0px_0px_0px_1px_rgba(26,26,0,0.16)] dark:bg-[#161615] dark:text-[#A1A09A] dark:shadow-[inset_0px_0px_0px_1px_#fffaed2d]">
                        No tasks found for this filter.
                    </div>
                ) : (
                    <ul className="flex flex-col gap-3">
                        {tasks.map((task) => {
                            const isEditing = editingId === task.id;

                            return (
                                <li
                                    key={task.id}
                                    className="rounded-lg bg-white p-4 shadow-[inset_0px_0px_0px_1px_rgba(26,26,0,0.16)] dark:bg-[#161615] dark:shadow-[inset_0px_0px_0px_1px_#fffaed2d]"
                                >
                                    {isEditing ? (
                                        <Form
                                            action={`/tasks/${task.id}`}
                                            method="patch"
                                            onSuccess={() => setEditingId(null)}
                                            className="flex flex-col gap-3"
                                        >
                                            {({ errors, processing }) => (
                                                <>
                                                    <div className="flex flex-col gap-1">
                                                        <label
                                                            htmlFor={`edit-title-${task.id}`}
                                                            className="text-xs font-medium text-[#706f6c] dark:text-[#A1A09A]"
                                                        >
                                                            Title
                                                        </label>
                                                        <input
                                                            id={`edit-title-${task.id}`}
                                                            name="title"
                                                            type="text"
                                                            required
                                                            maxLength={255}
                                                            defaultValue={task.title}
                                                            className="rounded-md border border-[#e3e3e0] bg-transparent px-3 py-1.5 text-sm outline-none focus:border-[#1b1b18] dark:border-[#3E3E3A] dark:focus:border-[#EDEDEC]"
                                                        />
                                                        {errors.title && (
                                                            <p className="text-xs text-red-600 dark:text-red-400">
                                                                {errors.title}
                                                            </p>
                                                        )}
                                                    </div>

                                                    <div className="flex flex-col gap-1">
                                                        <label
                                                            htmlFor={`edit-notes-${task.id}`}
                                                            className="text-xs font-medium text-[#706f6c] dark:text-[#A1A09A]"
                                                        >
                                                            Notes
                                                        </label>
                                                        <textarea
                                                            id={`edit-notes-${task.id}`}
                                                            name="notes"
                                                            rows={2}
                                                            maxLength={2000}
                                                            defaultValue={task.notes ?? ''}
                                                            className="rounded-md border border-[#e3e3e0] bg-transparent px-3 py-1.5 text-sm outline-none focus:border-[#1b1b18] dark:border-[#3E3E3A] dark:focus:border-[#EDEDEC]"
                                                        />
                                                        {errors.notes && (
                                                            <p className="text-xs text-red-600 dark:text-red-400">
                                                                {errors.notes}
                                                            </p>
                                                        )}
                                                    </div>

                                                    <div className="flex justify-end gap-2">
                                                        <button
                                                            type="button"
                                                            onClick={() => setEditingId(null)}
                                                            className="rounded-md border border-[#e3e3e0] px-3 py-1.5 text-xs font-medium transition hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#232321]"
                                                        >
                                                            Cancel
                                                        </button>
                                                        <button
                                                            type="submit"
                                                            disabled={processing}
                                                            className="rounded-md bg-[#1b1b18] px-3 py-1.5 text-xs font-medium text-white transition hover:bg-black disabled:opacity-60 dark:bg-[#eeeeec] dark:text-[#1C1C1A] dark:hover:bg-white"
                                                        >
                                                            {processing ? 'Saving...' : 'Save'}
                                                        </button>
                                                    </div>
                                                </>
                                            )}
                                        </Form>
                                    ) : (
                                        <div className="flex items-start justify-between gap-4">
                                            <div className="flex min-w-0 flex-1 items-start gap-3">
                                                <button
                                                    type="button"
                                                    onClick={() =>
                                                        router.patch(
                                                            `/tasks/${task.id}`,
                                                            { is_completed: !task.is_completed },
                                                            { preserveScroll: true },
                                                        )
                                                    }
                                                    aria-label={
                                                        task.is_completed
                                                            ? `Mark "${task.title}" as active`
                                                            : `Mark "${task.title}" as completed`
                                                    }
                                                    className={`mt-0.5 flex h-5 w-5 shrink-0 items-center justify-center rounded border text-xs transition ${
                                                        task.is_completed
                                                            ? 'border-emerald-600 bg-emerald-600 text-white dark:border-emerald-500 dark:bg-emerald-500'
                                                            : 'border-[#c8c8c3] hover:border-[#1b1b18] dark:border-[#4E4E4A] dark:hover:border-[#EDEDEC]'
                                                    }`}
                                                >
                                                    {task.is_completed ? '✓' : ''}
                                                </button>

                                                <div className="min-w-0 flex-1">
                                                    <p
                                                        className={`font-medium ${
                                                            task.is_completed
                                                                ? 'text-[#706f6c] line-through dark:text-[#A1A09A]'
                                                                : ''
                                                        }`}
                                                    >
                                                        {task.title}
                                                    </p>
                                                    {task.notes && (
                                                        <p className="mt-1 text-sm whitespace-pre-wrap text-[#706f6c] dark:text-[#A1A09A]">
                                                            {task.notes}
                                                        </p>
                                                    )}
                                                </div>
                                            </div>

                                            <div className="flex shrink-0 items-center gap-2">
                                                <span
                                                    className={`rounded-full px-2.5 py-0.5 text-xs font-medium ${
                                                        task.is_completed
                                                            ? 'bg-emerald-100 text-emerald-800 dark:bg-emerald-950 dark:text-emerald-300'
                                                            : 'bg-amber-100 text-amber-800 dark:bg-amber-950 dark:text-amber-300'
                                                    }`}
                                                >
                                                    {task.is_completed ? 'Completed' : 'Active'}
                                                </span>
                                                <button
                                                    type="button"
                                                    onClick={() => setEditingId(task.id)}
                                                    className="rounded-md border border-[#e3e3e0] px-2.5 py-1 text-xs font-medium transition hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#232321]"
                                                >
                                                    Edit
                                                </button>
                                                <button
                                                    type="button"
                                                    onClick={() =>
                                                        router.delete(`/tasks/${task.id}`, {
                                                            preserveScroll: true,
                                                        })
                                                    }
                                                    className="rounded-md border border-red-200 px-2.5 py-1 text-xs font-medium text-red-700 transition hover:bg-red-50 dark:border-red-900/60 dark:text-red-400 dark:hover:bg-red-950/50"
                                                >
                                                    Delete
                                                </button>
                                            </div>
                                        </div>
                                    )}
                                </li>
                            );
                        })}
                    </ul>
                )}
            </div>
        </AppLayout>
    );
}
