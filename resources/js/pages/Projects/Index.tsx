import { Link } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';
import type { Project } from '@/types';

interface Props {
    projects: Project[];
}

export default function Index({ projects }: Props) {
    return (
        <AppLayout title="Projects">
            <div className="flex flex-wrap items-center justify-between gap-4">
                <h1 className="font-display text-3xl font-semibold tracking-tight">Projects</h1>
                <Link href="/projects/create" className="btn-primary">
                    New project
                </Link>
            </div>

            {projects.length === 0 ? (
                <div className="mt-8 rounded-lg border border-dashed border-rule px-5 py-10 text-center">
                    <p className="text-steel">Create your first project to get a board for its tasks.</p>
                    <Link href="/projects/create" className="btn-primary mt-4">
                        New project
                    </Link>
                </div>
            ) : (
                <ul className="mt-8 divide-y divide-rule rounded-lg border border-rule bg-surface">
                    {projects.map((project) => (
                        <li key={project.id}>
                            <Link
                                href={`/projects/${project.id}`}
                                prefetch
                                className="flex items-center gap-4 px-4 py-4 hover:bg-paper"
                            >
                                <span className="min-w-0 flex-1">
                                    <span className="block font-medium">{project.name}</span>
                                    {project.description && (
                                        <span className="mt-0.5 block truncate text-sm text-steel">
                                            {project.description}
                                        </span>
                                    )}
                                </span>
                                <span className="shrink-0 text-sm text-steel">{project.tasks_count ?? 0} open</span>
                            </Link>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
