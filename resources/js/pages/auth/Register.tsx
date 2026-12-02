import { Form, Link } from '@inertiajs/react';

import Field from '@/components/Field';
import GuestLayout from '@/layouts/GuestLayout';

export default function Register() {
    return (
        <GuestLayout title="Create an account" heading="Create your account">
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="grid gap-5"
            >
                {({ errors, processing }) => (
                    <>
                        <Field id="name" label="Name" error={errors.name}>
                            <input
                                id="name"
                                name="name"
                                autoComplete="name"
                                required
                                autoFocus
                                aria-invalid={Boolean(errors.name)}
                                className="field-input"
                            />
                        </Field>

                        <Field id="email" label="Email" error={errors.email}>
                            <input
                                id="email"
                                name="email"
                                type="email"
                                autoComplete="email"
                                required
                                aria-invalid={Boolean(errors.email)}
                                className="field-input"
                            />
                        </Field>

                        <Field id="password" label="Password" error={errors.password}>
                            <input
                                id="password"
                                name="password"
                                type="password"
                                autoComplete="new-password"
                                required
                                aria-invalid={Boolean(errors.password)}
                                className="field-input"
                            />
                        </Field>

                        <Field id="password_confirmation" label="Confirm password">
                            <input
                                id="password_confirmation"
                                name="password_confirmation"
                                type="password"
                                autoComplete="new-password"
                                required
                                className="field-input"
                            />
                        </Field>

                        <button type="submit" disabled={processing} className="btn-primary w-full py-2.5">
                            {processing ? 'Creating account…' : 'Create account'}
                        </button>

                        <p className="text-center text-sm text-steel">
                            Already have an account?{' '}
                            <Link href="/login" className="font-medium text-quench hover:underline">
                                Log in
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </GuestLayout>
    );
}
