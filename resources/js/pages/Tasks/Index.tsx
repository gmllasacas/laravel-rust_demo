import { Head } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

export default function TasksIndex() {
    return (
        <AppLayout>
            <Head title="Tasks" />

            <div className="rounded-lg bg-white p-6 shadow-[inset_0px_0px_0px_1px_rgba(26,26,0,0.16)] dark:bg-[#161615] dark:shadow-[inset_0px_0px_0px_1px_#fffaed2d]">
                <h1 className="text-xl font-semibold">Tasks</h1>
                <p className="mt-1 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    Your tasks workspace is ready for Phase 3.
                </p>
            </div>
        </AppLayout>
    );
}
