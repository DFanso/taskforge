import { Head, Link } from '@inertiajs/react';

import Wordmark from '@/components/Wordmark';
import { priorityStripe } from '@/components/PriorityMark';
import type { Priority } from '@/types';

const preview: { column: string; tasks: { title: string; priority: Priority; note: string }[] }[] = [
    {
        column: 'To do',
        tasks: [
            { title: 'Write launch announcement', priority: 'high', note: 'Due today' },
            { title: 'Draft pricing page copy', priority: 'medium', note: 'Due Friday' },
        ],
    },
    {
        column: 'In progress',
        tasks: [{ title: 'Set up uptime monitoring', priority: 'medium', note: '2 comments' }],
    },
    {
        column: 'Done',
        tasks: [{ title: 'Pick a domain name', priority: 'low', note: 'Finished Monday' }],
    },
];

export default function Welcome() {
    return (
        <>
            <Head title="Plan projects on a board" />

            <div className="mx-auto flex min-h-screen max-w-6xl flex-col px-4 sm:px-6">
                <header className="flex items-center justify-between py-5">
                    <Wordmark />
                    <Link href="/login" className="text-sm font-medium text-steel hover:text-ink">
                        Log in
                    </Link>
                </header>

                <main className="grid flex-1 items-center gap-12 py-12 lg:grid-cols-[1.1fr_1fr]">
                    <section>
                        <h1 className="font-display text-[clamp(3.5rem,11vw,8.5rem)] leading-[0.88] font-bold tracking-[-0.03em]">
                            Task
                            <br />
                            Forge
                        </h1>
                        <p className="mt-8 max-w-md text-lg leading-relaxed text-steel">
                            Give every project its own board, see what's due this week at a glance, and get a morning
                            email before deadlines slip.
                        </p>
                        <div className="mt-8 flex flex-wrap gap-3">
                            <Link href="/register" className="btn-primary px-5 py-2.5">
                                Create an account
                            </Link>
                            <Link href="/login" className="btn-quiet px-5 py-2.5">
                                Log in
                            </Link>
                        </div>
                    </section>

                    <section
                        aria-label="Example project board"
                        className="grid gap-3 rounded-xl border border-rule bg-surface p-4 sm:grid-cols-3"
                    >
                        {preview.map((column) => (
                            <div key={column.column} className="rounded-lg bg-paper p-3">
                                <h2 className="mb-3 text-sm font-semibold">
                                    {column.column}{' '}
                                    <span className="font-normal text-steel">{column.tasks.length}</span>
                                </h2>
                                <ul className="grid gap-2">
                                    {column.tasks.map((task) => (
                                        <li
                                            key={task.title}
                                            className={`rounded-md border border-l-4 border-rule bg-surface p-2.5 ${priorityStripe[task.priority]}`}
                                        >
                                            <p className="text-sm leading-snug font-medium">{task.title}</p>
                                            <p className="mt-1 text-xs text-steel">{task.note}</p>
                                        </li>
                                    ))}
                                </ul>
                            </div>
                        ))}
                    </section>
                </main>

                <footer className="py-6 text-xs text-steel">Built with Laravel for Rust.</footer>
            </div>
        </>
    );
}
