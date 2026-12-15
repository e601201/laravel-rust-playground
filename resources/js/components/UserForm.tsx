import { Form, Link } from '@inertiajs/react';

export default function UserForm() {
    return (
        <Form
            action="/users"
            method="post"
            resetOnError={['password', 'password_confirmation']}
            className="flex flex-col gap-5"
        >
            {({ errors, processing }) => (
                <>
                    <Field label="Name" name="name" error={errors.name} required />
                    <Field label="Email" name="email" type="email" error={errors.email} required />
                    <Field
                        label="Password"
                        name="password"
                        type="password"
                        autoComplete="new-password"
                        error={errors.password}
                        required
                    />
                    <Field
                        label="Confirm password"
                        name="password_confirmation"
                        type="password"
                        autoComplete="new-password"
                        required
                    />

                    <div className="flex items-center gap-4">
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-sm bg-[#1b1b18] px-4 py-2 font-medium text-white hover:bg-black disabled:opacity-50 dark:bg-[#eeeeec] dark:text-[#1C1C1A] dark:hover:bg-white"
                        >
                            Create
                        </button>
                        <Link href="/users" className="hover:underline">
                            Cancel
                        </Link>
                    </div>
                </>
            )}
        </Form>
    );
}

interface FieldProps {
    label: string;
    name: string;
    type?: string;
    autoComplete?: string;
    error?: string;
    required?: boolean;
}

function Field({ label, name, type = 'text', error, ...input }: FieldProps) {
    return (
        <div className="flex flex-col gap-1.5">
            <label htmlFor={name} className="font-medium">
                {label}
            </label>
            <input
                id={name}
                name={name}
                type={type}
                aria-invalid={Boolean(error)}
                aria-describedby={error ? `${name}-error` : undefined}
                className="rounded-sm border border-[#19140035] bg-white px-3 py-2 dark:border-[#3E3E3A] dark:bg-[#161615]"
                {...input}
            />
            {error && (
                <p id={`${name}-error`} className="text-red-600 dark:text-red-400">
                    {error}
                </p>
            )}
        </div>
    );
}
