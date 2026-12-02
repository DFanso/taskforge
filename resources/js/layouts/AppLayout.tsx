import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import Toast from '@/components/Toast';
import Wordmark from '@/components/Wordmark';

interface Props {
    title: string;
    children: ReactNode;
}

const navigation = [
    { href: '/dashboard', label: 'Dashboard' },
    { href: '/projects', label: 'Projects' },
];

export default function AppLayout({ title, children }: Props) {
    const { url, props } = usePage();
    const user = props.auth.user;

    return (
        <>
            <Head title={title} />

            <header className="border-b border-rule bg-surface">
                <div className="mx-auto flex max-w-6xl flex-wrap items-center gap-x-8 gap-y-3 px-4 py-3 sm:px-6">
                    <Link href="/dashboard" aria-label="TaskForge dashboard">
                        <Wordmark />
                    </Link>

                    <nav className="order-last -mx-3 flex w-full gap-1 text-sm sm:order-none sm:mx-0 sm:w-auto">
                        {navigation.map((item) => {
                            const active = url === item.href || url.startsWith(`${item.href}/`);

                            return (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    prefetch
                                    aria-current={active ? 'page' : undefined}
                                    className={`rounded-md px-3 py-1.5 ${
                                        active ? 'bg-paper font-medium text-ink' : 'text-steel hover:text-ink'
                                    }`}
                                >
                                    {item.label}
                                </Link>
                            );
                        })}
                    </nav>

                    <div className="ml-auto flex items-center gap-3 text-sm">
                        <span className="hidden text-steel sm:inline">{user?.name}</span>
                        <Link href="/logout" method="post" as="button" className="btn-quiet py-1.5">
                            Log out
                        </Link>
                    </div>
                </div>
            </header>

            <main className="mx-auto max-w-6xl px-4 py-8 sm:px-6 sm:py-10">{children}</main>

            <Toast />
        </>
    );
}
