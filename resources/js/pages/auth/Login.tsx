import { Form, Link } from '@inertiajs/react';

import Field from '@/components/Field';
import GuestLayout from '@/layouts/GuestLayout';

export default function Login() {
    return (
        <GuestLayout title="Log in" heading="Log in to TaskForge">
            <Form action="/login" method="post" resetOnError={['password']} className="grid gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field id="email" label="Email" error={errors.email}>
                            <input
                                id="email"
                                name="email"
                                type="email"
                                autoComplete="email"
                                required
                                autoFocus
                                aria-invalid={Boolean(errors.email)}
                                aria-describedby={errors.email ? 'email-error' : undefined}
                                className="field-input"
                            />
                        </Field>

                        <Field id="password" label="Password" error={errors.password}>
                            <input
                                id="password"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                                aria-invalid={Boolean(errors.password)}
                                className="field-input"
                            />
                        </Field>

                        <label className="flex items-center gap-2 text-sm">
                            <input type="checkbox" name="remember" value="1" className="size-4 accent-quench" />
                            Keep me logged in
                        </label>

                        <button type="submit" disabled={processing} className="btn-primary w-full py-2.5">
                            {processing ? 'Logging in…' : 'Log in'}
                        </button>

                        <p className="text-center text-sm text-steel">
                            New here?{' '}
                            <Link href="/register" className="font-medium text-quench hover:underline">
                                Create an account
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </GuestLayout>
    );
}
