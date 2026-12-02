import { Link } from '@inertiajs/react';

import { priorityStripe } from '@/components/PriorityMark';
import AppLayout from '@/layouts/AppLayout';
import { formatDue } from '@/lib/dates';
import type { Task } from '@/types';

interface Props {
    stats: { projects: number; open: number; overdue: number };
    upcoming: (Task & { project: { id: number; name: string } })[];
}

function plural(count: number, word: string) {
    return `${count} ${word}${count === 1 ? '' : 's'}`;
}

export default function Dashboard({ stats, upcoming }: Props) {
    return (
        <AppLayout title="Dashboard">
            <h1 className="font-display text-3xl font-semibold tracking-tight">Dashboard</h1>

            <p className="mt-3 max-w-2xl text-lg text-steel">
                You have <strong className="font-semibold text-ink">{plural(stats.open, 'open task')}</strong> across{' '}
                <strong className="font-semibold text-ink">{plural(stats.projects, 'project')}</strong>.
                {stats.overdue > 0 && (
                    <>
                        {' '}
                        <strong className="font-semibold text-ember">{stats.overdue} overdue.</strong>
                    </>
                )}
            </p>

            <section className="mt-10" aria-labelledby="upcoming-heading">
                <h2 id="upcoming-heading" className="mb-3 text-sm font-semibold">
                    Due in the next 7 days
                </h2>

                {upcoming.length === 0 ? (
                    <div className="rounded-lg border border-dashed border-rule px-5 py-8 text-sm text-steel">
                        Nothing is due this week. Give tasks a due date on a{' '}
                        <Link href="/projects" className="font-medium text-quench hover:underline">
                            project board
                        </Link>{' '}
                        to see them here.
                    </div>
                ) : (
                    <ul className="divide-y divide-rule rounded-lg border border-rule bg-surface">
                        {upcoming.map((task) => (
                            <li key={task.id}>
                                <Link
                                    href={`/projects/${task.project.id}/tasks/${task.id}`}
                                    className={`grid gap-1 border-l-4 px-4 py-3 hover:bg-paper sm:grid-cols-[8rem_1fr_auto] sm:items-center sm:gap-4 ${priorityStripe[task.priority]}`}
                                >
                                    <span className="text-sm font-medium">{task.due_on && formatDue(task.due_on)}</span>
                                    <span className="text-sm">{task.title}</span>
                                    <span className="text-sm text-steel">{task.project.name}</span>
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </AppLayout>
    );
}
