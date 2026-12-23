interface Props {
    label: string;
    name: string;
    type?: string;
    defaultValue?: string;
    autoComplete?: string;
    error?: string;
    required?: boolean;
}

export default function Field({ label, name, type = 'text', error, ...input }: Props) {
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
