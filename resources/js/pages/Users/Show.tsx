import { Link } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';
import type { User } from '../../types/user';

interface Props {
    user: User;
}

export default function Show({ user }: Props) {
    return (
        <AppLayout
            title={user.name}
            actions={
                <Link href={`/users/${user.id}/edit`} className="hover:underline">
                    Edit
                </Link>
            }
        >
            <dl className="grid grid-cols-[auto_1fr] gap-x-8 gap-y-3">
                <dt className="text-[#706f6c] dark:text-[#A1A09A]">ID</dt>
                <dd>{user.id}</dd>
                <dt className="text-[#706f6c] dark:text-[#A1A09A]">Email</dt>
                <dd className="break-all">{user.email}</dd>
                <dt className="text-[#706f6c] dark:text-[#A1A09A]">Created</dt>
                <dd>{user.created_at.slice(0, 10)}</dd>
            </dl>
        </AppLayout>
    );
}
