import type { ReactNode } from 'react';

interface Props {
    id: string;
    label: string;
    error?: string;
    children: ReactNode;
}

export default function Field({ id, label, error, children }: Props) {
    return (
        <div>
            <label htmlFor={id} className="field-label">
                {label}
            </label>
            {children}
            {error && (
                <p id={`${id}-error`} className="field-error">
                    {error}
                </p>
            )}
        </div>
    );
}
