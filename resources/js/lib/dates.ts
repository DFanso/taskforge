const DAY = 24 * 60 * 60 * 1000;

/** Parses a `YYYY-MM-DD` date as local midnight, so it isn't shifted by the UTC offset. */
export function parseDate(value: string): Date {
    const [year, month, day] = value.split('-').map(Number);

    return new Date(year, month - 1, day);
}

function startOfToday(): Date {
    const now = new Date();

    return new Date(now.getFullYear(), now.getMonth(), now.getDate());
}

export function daysFromToday(value: string): number {
    return Math.round((parseDate(value).getTime() - startOfToday().getTime()) / DAY);
}

export function isOverdue(value: string | null): boolean {
    return value !== null && daysFromToday(value) < 0;
}

export function formatDue(value: string): string {
    const days = daysFromToday(value);

    if (days === 0) return 'Today';
    if (days === 1) return 'Tomorrow';
    if (days === -1) return 'Yesterday';

    return parseDate(value).toLocaleDateString(undefined, { weekday: 'short', day: 'numeric', month: 'short' });
}

export function formatTimestamp(value: string): string {
    return new Date(value).toLocaleString(undefined, {
        day: 'numeric',
        month: 'short',
        hour: 'numeric',
        minute: '2-digit',
    });
}
