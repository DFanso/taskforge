import { Head, Link } from '@inertiajs/react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <>
            <Head title={error.message} />

            <main className="flex min-h-screen flex-col items-center justify-center gap-6 px-4 text-center">
                <p className="font-display text-7xl font-bold tracking-tight text-steel/40">{error.status}</p>
                <p className="text-lg">{error.message}</p>
                <Link href="/dashboard" className="btn-quiet">
                    Back to your dashboard
                </Link>
            </main>
        </>
    );
}
