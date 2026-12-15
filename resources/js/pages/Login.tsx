import { Form } from '@inertiajs/react';

import Field from '../components/Field';
import AppLayout from '../layouts/AppLayout';

export default function Login() {
    return (
        <AppLayout title="Log in">
            <Form action="/login" method="post" resetOnError={['password']} className="flex max-w-sm flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            error={errors.email}
                            required
                        />
                        <Field
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            error={errors.password}
                            required
                        />
                        <label className="flex items-center gap-2">
                            <input type="checkbox" name="remember" />
                            Remember me
                        </label>
                        <button
                            type="submit"
                            disabled={processing}
                            className="self-start rounded-sm bg-[#1b1b18] px-4 py-2 font-medium text-white hover:bg-black disabled:opacity-50 dark:bg-[#eeeeec] dark:text-[#1C1C1A] dark:hover:bg-white"
                        >
                            Log in
                        </button>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
