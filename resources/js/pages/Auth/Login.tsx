import { Form, Head, Link } from '@inertiajs/react';

export default function Login() {
    return (
        <>
            <Head title="Log in" />

            <div className="flex min-h-screen flex-col items-center justify-center bg-[#FDFDFC] p-6 text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <div className="w-full max-w-md rounded-lg bg-white p-8 shadow-[inset_0px_0px_0px_1px_rgba(26,26,0,0.16)] dark:bg-[#161615] dark:shadow-[inset_0px_0px_0px_1px_#fffaed2d]">
                    <h1 className="mb-1 text-xl font-semibold">Log in</h1>
                    <p className="mb-6 text-sm text-[#706f6c] dark:text-[#A1A09A]">Sign in to access your tasks.</p>

                    <Form action="/login" method="post" className="flex flex-col gap-4">
                        {({ errors, processing }) => (
                            <>
                                <div className="flex flex-col gap-1.5">
                                    <label htmlFor="email" className="text-sm font-medium">
                                        Email
                                    </label>
                                    <input
                                        id="email"
                                        name="email"
                                        type="email"
                                        required
                                        autoComplete="email"
                                        className="rounded-md border border-[#e3e3e0] bg-transparent px-3 py-2 text-sm outline-none focus:border-[#1b1b18] dark:border-[#3E3E3A] dark:focus:border-[#EDEDEC]"
                                    />
                                    {errors.email && (
                                        <p className="text-xs text-red-600 dark:text-red-400">{errors.email}</p>
                                    )}
                                </div>

                                <div className="flex flex-col gap-1.5">
                                    <label htmlFor="password" className="text-sm font-medium">
                                        Password
                                    </label>
                                    <input
                                        id="password"
                                        name="password"
                                        type="password"
                                        required
                                        autoComplete="current-password"
                                        className="rounded-md border border-[#e3e3e0] bg-transparent px-3 py-2 text-sm outline-none focus:border-[#1b1b18] dark:border-[#3E3E3A] dark:focus:border-[#EDEDEC]"
                                    />
                                    {errors.password && (
                                        <p className="text-xs text-red-600 dark:text-red-400">{errors.password}</p>
                                    )}
                                </div>

                                <label className="flex items-center gap-2 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                                    <input
                                        type="checkbox"
                                        name="remember"
                                        value="true"
                                        className="rounded border-[#e3e3e0] dark:border-[#3E3E3A]"
                                    />
                                    Remember me
                                </label>

                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="mt-2 rounded-md bg-[#1b1b18] px-4 py-2 text-sm font-medium text-white transition hover:bg-black disabled:opacity-60 dark:bg-[#eeeeec] dark:text-[#1C1C1A] dark:hover:bg-white"
                                >
                                    {processing ? 'Signing in...' : 'Log in'}
                                </button>
                            </>
                        )}
                    </Form>

                    <p className="mt-6 text-center text-sm text-[#706f6c] dark:text-[#A1A09A]">
                        Don&apos;t have an account?{' '}
                        <Link
                            href="/register"
                            className="font-medium text-[#1b1b18] underline underline-offset-4 dark:text-[#EDEDEC]"
                        >
                            Register
                        </Link>
                    </p>
                </div>
            </div>
        </>
    );
}
