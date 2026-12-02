import { daysFromToday, formatDue, isOverdue } from '@/lib/dates';

interface Props {
    value: string | null;
    done?: boolean;
}

export default function DueDate({ value, done = false }: Props) {
    if (value === null) return null;

    const overdue = !done && isOverdue(value);
    const relative = Math.abs(daysFromToday(value)) <= 1;
    const when = relative ? formatDue(value).toLowerCase() : formatDue(value);

    return (
        <time dateTime={value} className={overdue ? 'font-medium text-ember' : 'text-steel'}>
            {overdue ? `Overdue since ${when}` : `Due ${when}`}
        </time>
    );
}
