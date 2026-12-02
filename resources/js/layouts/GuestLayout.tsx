import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import Wordmark from '@/components/Wordmark';

interface Props {
    title: string;
    heading: string;
    children: ReactNode;
}

export default function GuestLayout({ title, heading, children }: Props) {
    return (
        <>
            <Head title={title} />

            <div className="flex min-h-screen flex-col items-center px-4 py-12 sm:justify-center">
                <Link href="/" aria-label="TaskForge home" className="mb-8">
                    <Wordmark />
                </Link>

                <main className="w-full max-w-sm rounded-lg border border-rule bg-surface p-6 sm:p-8">
                    <h1 className="mb-6 font-display text-2xl font-semibold tracking-tight">{heading}</h1>
                    {children}
                </main>
            </div>
        </>
    );
}
