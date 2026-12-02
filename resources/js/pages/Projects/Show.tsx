import { Form, Link } from '@inertiajs/react';

import DueDate from '@/components/DueDate';
import Field from '@/components/Field';
import { priorityStripe } from '@/components/PriorityMark';
import AppLayout from '@/layouts/AppLayout';
import type { Project, Task, TaskStatus } from '@/types';
import { priorities, statuses } from '@/types';

interface Props {
    project: Project;
    tasks: Task[];
}

const moves: Record<TaskStatus, { to: TaskStatus; label: string }[]> = {
    todo: [{ to: 'in_progress', label: 'Start' }],
    in_progress: [
        { to: 'todo', label: 'Move back' },
        { to: 'done', label: 'Finish' },
    ],
    done: [{ to: 'in_progress', label: 'Reopen' }],
};

export default function Show({ project, tasks }: Props) {
    return (
        <AppLayout title={project.name}>
            <div className="flex flex-wrap items-start justify-between gap-4">
                <div className="min-w-0">
                    <Link href="/projects" className="text-sm text-steel hover:text-ink">
                        Projects
                    </Link>
                    <h1 className="mt-1 font-display text-3xl font-semibold tracking-tight">{project.name}</h1>
                    {project.description && <p className="mt-2 max-w-2xl text-steel">{project.description}</p>}
                </div>
                <Link href={`/projects/${project.id}/edit`} className="btn-quiet">
                    Edit project
                </Link>
            </div>

            <NewTaskForm project={project} />

            <div className="mt-8 grid gap-4 md:grid-cols-3">
                {statuses.map((status) => {
                    const column = tasks.filter((task) => task.status === status.value);

                    return (
                        <section
                            key={status.value}
                            aria-labelledby={`column-${status.value}`}
                            className="rounded-lg bg-surface/60 p-3 ring-1 ring-rule"
                        >
                            <h2 id={`column-${status.value}`} className="mb-3 px-1 text-sm font-semibold">
                                {status.label} <span className="font-normal text-steel">{column.length}</span>
                            </h2>

                            {column.length === 0 ? (
                                <p className="px-1 py-4 text-sm text-steel">No tasks here.</p>
                            ) : (
                                <ul className="grid gap-2">
                                    {column.map((task) => (
                                        <TaskCard key={task.id} project={project} task={task} />
                                    ))}
                                </ul>
                            )}
                        </section>
                    );
                })}
            </div>
        </AppLayout>
    );
}

function TaskCard({ project, task }: { project: Project; task: Task }) {
    const url = `/projects/${project.id}/tasks/${task.id}`;
    const done = task.status === 'done';

    return (
        <li className={`rounded-md border border-l-4 border-rule bg-surface p-3 ${priorityStripe[task.priority]}`}>
            <Link
                href={url}
                className={`text-sm leading-snug font-medium hover:underline ${done ? 'text-steel line-through' : ''}`}
            >
                {task.title}
            </Link>

            <div className="mt-2 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs">
                <DueDate value={task.due_on} done={done} />
                {(task.comments_count ?? 0) > 0 && (
                    <span className="text-steel">
                        {task.comments_count} {task.comments_count === 1 ? 'comment' : 'comments'}
                    </span>
                )}
            </div>

            <div className="mt-3 flex gap-2">
                {moves[task.status].map((move) => (
                    <Link
                        key={move.to}
                        href={url}
                        method="patch"
                        data={{ status: move.to }}
                        as="button"
                        preserveScroll
                        className="rounded border border-rule px-2 py-1 text-xs font-medium text-steel hover:border-quench hover:text-quench"
                    >
                        {move.label}
                    </Link>
                ))}
            </div>
        </li>
    );
}

function NewTaskForm({ project }: { project: Project }) {
    return (
        <Form
            action={`/projects/${project.id}/tasks`}
            method="post"
            resetOnSuccess={['title', 'due_on']}
            options={{ preserveScroll: true }}
            className="mt-8 grid gap-3 rounded-lg border border-rule bg-surface p-4 sm:grid-cols-[1fr_9rem_11rem_auto] sm:items-end"
        >
            {({ errors, processing }) => (
                <>
                    <Field id="title" label="New task" error={errors.title}>
                        <input
                            id="title"
                            name="title"
                            required
                            maxLength={255}
                            placeholder="What needs doing?"
                            aria-invalid={Boolean(errors.title)}
                            className="field-input"
                        />
                    </Field>

                    <Field id="priority" label="Priority" error={errors.priority}>
                        <select id="priority" name="priority" defaultValue="medium" className="field-input">
                            {priorities.map((priority) => (
                                <option key={priority.value} value={priority.value}>
                                    {priority.label}
                                </option>
                            ))}
                        </select>
                    </Field>

                    <Field id="due_on" label="Due date" error={errors.due_on}>
                        <input id="due_on" name="due_on" type="date" className="field-input" />
                    </Field>

                    <button type="submit" disabled={processing} className="btn-primary">
                        Add task
                    </button>
                </>
            )}
        </Form>
    );
}
