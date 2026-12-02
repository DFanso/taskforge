import { Form, Link, router, usePage } from '@inertiajs/react';

import Field from '@/components/Field';
import PriorityMark from '@/components/PriorityMark';
import AppLayout from '@/layouts/AppLayout';
import { formatTimestamp } from '@/lib/dates';
import type { Comment, Project, Task } from '@/types';
import { priorities, statuses } from '@/types';

interface Props {
    project: Project;
    task: Task;
    comments: Comment[];
}

export default function Show({ project, task, comments }: Props) {
    const url = `/projects/${project.id}/tasks/${task.id}`;

    function destroy() {
        if (window.confirm(`Delete "${task.title}"? This can't be undone.`)) {
            router.delete(url);
        }
    }

    return (
        <AppLayout title={task.title}>
            <Link href={`/projects/${project.id}`} className="text-sm text-steel hover:text-ink">
                {project.name}
            </Link>
            <h1 className="mt-1 font-display text-3xl font-semibold tracking-tight break-words">{task.title}</h1>
            <div className="mt-2 flex flex-wrap items-center gap-x-4 gap-y-1 text-sm text-steel">
                <PriorityMark priority={task.priority} />
                <span>Created {formatTimestamp(task.created_at)}</span>
                {task.completed_at && <span>Finished {formatTimestamp(task.completed_at)}</span>}
            </div>

            <div className="mt-8 grid gap-10 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
                <section aria-labelledby="details-heading">
                    <h2 id="details-heading" className="mb-4 font-semibold">
                        Details
                    </h2>

                    <Form action={url} method="patch" options={{ preserveScroll: true }} className="grid gap-5">
                        {({ errors, processing, isDirty }) => (
                            <>
                                <Field id="title" label="Title" error={errors.title}>
                                    <input
                                        id="title"
                                        name="title"
                                        defaultValue={task.title}
                                        required
                                        maxLength={255}
                                        aria-invalid={Boolean(errors.title)}
                                        className="field-input"
                                    />
                                </Field>

                                <Field id="description" label="Description" error={errors.description}>
                                    <textarea
                                        id="description"
                                        name="description"
                                        rows={5}
                                        defaultValue={task.description ?? ''}
                                        maxLength={5000}
                                        className="field-input"
                                    />
                                </Field>

                                <div className="grid gap-5 sm:grid-cols-3">
                                    <Field id="status" label="Status" error={errors.status}>
                                        <select
                                            id="status"
                                            name="status"
                                            defaultValue={task.status}
                                            className="field-input"
                                        >
                                            {statuses.map((status) => (
                                                <option key={status.value} value={status.value}>
                                                    {status.label}
                                                </option>
                                            ))}
                                        </select>
                                    </Field>

                                    <Field id="priority" label="Priority" error={errors.priority}>
                                        <select
                                            id="priority"
                                            name="priority"
                                            defaultValue={task.priority}
                                            className="field-input"
                                        >
                                            {priorities.map((priority) => (
                                                <option key={priority.value} value={priority.value}>
                                                    {priority.label}
                                                </option>
                                            ))}
                                        </select>
                                    </Field>

                                    <Field id="due_on" label="Due date" error={errors.due_on}>
                                        <input
                                            id="due_on"
                                            name="due_on"
                                            type="date"
                                            defaultValue={task.due_on ?? ''}
                                            className="field-input"
                                        />
                                    </Field>
                                </div>

                                <div className="flex flex-wrap gap-3">
                                    <button type="submit" disabled={processing || !isDirty} className="btn-primary">
                                        Save changes
                                    </button>
                                    <button type="button" onClick={destroy} className="btn-danger">
                                        Delete task
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                </section>

                <Comments url={url} comments={comments} />
            </div>
        </AppLayout>
    );
}

function Comments({ url, comments }: { url: string; comments: Comment[] }) {
    const user = usePage().props.auth.user;

    return (
        <section aria-labelledby="comments-heading">
            <h2 id="comments-heading" className="mb-4 font-semibold">
                Comments <span className="font-normal text-steel">{comments.length}</span>
            </h2>

            {comments.length > 0 && (
                <ol className="mb-6 grid gap-4">
                    {comments.map((comment) => (
                        <li key={comment.id} className="rounded-lg border border-rule bg-surface p-4">
                            <div className="flex items-baseline justify-between gap-3 text-sm">
                                <span className="font-medium">{comment.user?.name}</span>
                                <time dateTime={comment.created_at} className="text-xs text-steel">
                                    {formatTimestamp(comment.created_at)}
                                </time>
                            </div>
                            <p className="mt-2 text-sm leading-relaxed whitespace-pre-line">{comment.body}</p>
                            {user?.id === comment.user_id && (
                                <Link
                                    href={`${url}/comments/${comment.id}`}
                                    method="delete"
                                    as="button"
                                    preserveScroll
                                    className="mt-2 text-xs text-steel hover:text-ember"
                                >
                                    Delete
                                </Link>
                            )}
                        </li>
                    ))}
                </ol>
            )}

            <Form
                action={`${url}/comments`}
                method="post"
                resetOnSuccess
                options={{ preserveScroll: true }}
                className="grid gap-3"
            >
                {({ errors, processing }) => (
                    <>
                        <Field id="body" label="Add a comment" error={errors.body}>
                            <textarea
                                id="body"
                                name="body"
                                rows={3}
                                required
                                maxLength={5000}
                                aria-invalid={Boolean(errors.body)}
                                className="field-input"
                            />
                        </Field>
                        <div>
                            <button type="submit" disabled={processing} className="btn-quiet">
                                Post comment
                            </button>
                        </div>
                    </>
                )}
            </Form>
        </section>
    );
}
