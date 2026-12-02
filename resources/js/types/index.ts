export type TaskStatus = 'todo' | 'in_progress' | 'done';

export type Priority = 'low' | 'medium' | 'high';

export interface User {
    id: number;
    name: string;
    email: string;
}

export interface Project {
    id: number;
    user_id: number;
    name: string;
    description: string | null;
    created_at: string;
    updated_at: string;
    tasks_count?: number;
}

export interface Task {
    id: number;
    project_id: number;
    title: string;
    description: string | null;
    status: TaskStatus;
    priority: Priority;
    due_on: string | null;
    completed_at: string | null;
    created_at: string;
    updated_at: string;
    comments_count?: number;
    project?: Project;
}

export interface Comment {
    id: number;
    task_id: number;
    user_id: number;
    body: string;
    created_at: string;
    updated_at: string;
    user?: User;
}

export const statuses: { value: TaskStatus; label: string }[] = [
    { value: 'todo', label: 'To do' },
    { value: 'in_progress', label: 'In progress' },
    { value: 'done', label: 'Done' },
];

export const priorities: { value: Priority; label: string }[] = [
    { value: 'high', label: 'High' },
    { value: 'medium', label: 'Medium' },
    { value: 'low', label: 'Low' },
];
