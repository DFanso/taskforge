import { usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

export default function Toast() {
    const { flash } = usePage();
    const [message, setMessage] = useState<string | null>(null);

    useEffect(() => {
        if (typeof flash.toast !== 'string') return;

        setMessage(flash.toast);
        const timer = setTimeout(() => setMessage(null), 4000);

        return () => clearTimeout(timer);
    }, [flash]);

    return (
        <div
            role="status"
            aria-live="polite"
            className="pointer-events-none fixed inset-x-0 bottom-6 flex justify-center px-4"
        >
            {message && (
                <p className="rounded-md bg-ink px-4 py-2.5 text-sm font-medium text-paper shadow-lg">{message}</p>
            )}
        </div>
    );
}
