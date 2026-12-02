import type { Priority } from '@/types';

export const priorityStripe: Record<Priority, string> = {
    high: 'border-l-ember',
    medium: 'border-l-amber',
    low: 'border-l-rule',
};

const labels: Record<Priority, string> = {
    high: 'High priority',
    medium: 'Medium priority',
    low: 'Low priority',
};

export default function PriorityMark({ priority }: { priority: Priority }) {
    return (
        <span className="inline-flex items-center gap-1.5 text-xs text-steel">
            <span aria-hidden="true" className={`h-3 border-l-4 ${priorityStripe[priority]}`} />
            {labels[priority]}
        </span>
    );
}
