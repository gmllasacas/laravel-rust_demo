import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedAuthProps } from '../types/auth';

interface AppLayoutProps {
    children: ReactNode;
}

export default function AppLayout({ children }: AppLayoutProps) {
    const { auth, name } = usePage<SharedAuthProps>().props;

    return (
        <div className="min-h-screen bg-[#FDFDFC] text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
            <header className="border-b border-[#e3e3e0] bg-white dark:border-[#3E3E3A] dark:bg-[#161615]">
                <div className="mx-auto flex max-w-4xl items-center justify-between px-6 py-4">
                    <Link href="/tasks" className="text-base font-semibold tracking-tight">
                        {name ?? 'Laravel Rust'}
                    </Link>

                    {auth.user && (
                        <div className="flex items-center gap-4 text-sm">
                            <span className="text-[#706f6c] dark:text-[#A1A09A]">{auth.user.name}</span>

                            <Form action="/logout" method="post">
                                {({ processing }) => (
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="rounded-md border border-[#e3e3e0] px-3 py-1.5 text-sm font-medium transition hover:bg-[#f5f5f3] disabled:opacity-60 dark:border-[#3E3E3A] dark:hover:bg-[#232321]"
                                    >
                                        {processing ? 'Logging out...' : 'Log out'}
                                    </button>
                                )}
                            </Form>
                        </div>
                    )}
                </div>
            </header>

            <main className="mx-auto max-w-4xl px-6 py-8">{children}</main>
        </div>
    );
}
