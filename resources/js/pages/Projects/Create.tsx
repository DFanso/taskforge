import ProjectForm from '@/components/ProjectForm';
import AppLayout from '@/layouts/AppLayout';

export default function Create() {
    return (
        <AppLayout title="New project">
            <h1 className="mb-6 font-display text-3xl font-semibold tracking-tight">New project</h1>
            <ProjectForm />
        </AppLayout>
    );
}
