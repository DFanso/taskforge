import { Form, Link } from '@inertiajs/react';

import Field from '@/components/Field';
import type { Project } from '@/types';

interface Props {
    project?: Project;
}

export default function ProjectForm({ project }: Props) {
    const editing = project !== undefined;

    return (
        <Form
            action={editing ? `/projects/${project.id}` : '/projects'}
            method={editing ? 'patch' : 'post'}
            className="grid max-w-xl gap-5"
        >
            {({ errors, processing }) => (
                <>
                    <Field id="name" label="Name" error={errors.name}>
                        <input
                            id="name"
                            name="name"
                            defaultValue={project?.name}
                            required
                            maxLength={100}
                            autoFocus
                            aria-invalid={Boolean(errors.name)}
                            className="field-input"
                        />
                    </Field>

                    <Field id="description" label="Description (optional)" error={errors.description}>
                        <textarea
                            id="description"
                            name="description"
                            rows={4}
                            defaultValue={project?.description ?? ''}
                            maxLength={2000}
                            aria-invalid={Boolean(errors.description)}
                            className="field-input"
                        />
                    </Field>

                    <div className="flex gap-3">
                        <button type="submit" disabled={processing} className="btn-primary">
                            {editing ? 'Save changes' : 'Create project'}
                        </button>
                        <Link href={editing ? `/projects/${project.id}` : '/projects'} className="btn-quiet">
                            Cancel
                        </Link>
                    </div>
                </>
            )}
        </Form>
    );
}
