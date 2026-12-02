import { router } from '@inertiajs/react';

import ProjectForm from '@/components/ProjectForm';
import AppLayout from '@/layouts/AppLayout';
import type { Project } from '@/types';

interface Props {
    project: Project;
}

export default function Edit({ project }: Props) {
    function destroy() {
        if (window.confirm(`Delete "${project.name}" and all of its tasks? This can't be undone.`)) {
            router.delete(`/projects/${project.id}`);
        }
    }

    return (
        <AppLayout title={`Edit ${project.name}`}>
            <h1 className="mb-6 font-display text-3xl font-semibold tracking-tight">Edit project</h1>
            <ProjectForm project={project} />

            <section className="mt-12 max-w-xl border-t border-rule pt-6" aria-labelledby="delete-heading">
                <h2 id="delete-heading" className="font-semibold">
                    Delete project
                </h2>
                <p className="mt-1 text-sm text-steel">Deleting a project also deletes its tasks and comments.</p>
                <button type="button" onClick={destroy} className="btn-danger mt-4">
                    Delete project
                </button>
            </section>
        </AppLayout>
    );
}
