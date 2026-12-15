import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Props {
    title: string;
    actions?: ReactNode;
    children: ReactNode;
}

interface SharedProps {
    auth: { user: { id: number; name: string } | null };
    [key: string]: unknown;
}

export default function AppLayout({ title, actions, children }: Props) {
    const { flash, props } = usePage<SharedProps>();
    const { toast } = flash;
    const { user } = props.auth;

    return (
        <>
            <Head title={title} />

            <div className="min-h-screen bg-[#FDFDFC] px-6 py-10 text-sm text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <main className="mx-auto flex max-w-3xl flex-col gap-6">
                    {user && (
                        <nav className="flex flex-wrap items-center justify-between gap-4 text-[#706f6c] dark:text-[#A1A09A]">
                            <Link href="/users" className="hover:underline">
                                Users
                            </Link>
                            <div className="flex items-center gap-4">
                                <Link href={`/users/${user.id}`} className="hover:underline">
                                    {user.name}
                                </Link>
                                <Link
                                    href="/logout"
                                    method="post"
                                    as="button"
                                    className="cursor-pointer hover:underline"
                                >
                                    Log out
                                </Link>
                            </div>
                        </nav>
                    )}

                    <header className="flex flex-wrap items-center justify-between gap-4">
                        <h1 className="text-xl font-medium">{title}</h1>
                        {actions && <div className="flex items-center gap-3">{actions}</div>}
                    </header>

                    {typeof toast === 'string' && (
                        <div
                            role="status"
                            className="rounded-sm border border-green-600/30 bg-green-600/10 px-4 py-2 text-green-800 dark:text-green-300"
                        >
                            {toast}
                        </div>
                    )}

                    {children}
                </main>
            </div>
        </>
    );
}
