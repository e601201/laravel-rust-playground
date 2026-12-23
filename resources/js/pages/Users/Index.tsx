import { Link } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';
import type { User } from '../../types/user';

interface Props {
    users: {
        data: User[];
        current_page: number;
        last_page: number;
        prev_page_url: string | null;
        next_page_url: string | null;
    };
}

export default function Index({ users }: Props) {
    return (
        <AppLayout
            title="Users"
            actions={
                <Link href="/users/create" className="font-medium underline underline-offset-4">
                    New user
                </Link>
            }
        >
            {users.data.length === 0 ? (
                <p className="text-[#706f6c] dark:text-[#A1A09A]">No users to show.</p>
            ) : (
                <div className="overflow-x-auto">
                    <table className="w-full text-left">
                        <thead className="text-[#706f6c] dark:text-[#A1A09A]">
                            <tr>
                                <th className="py-2 pr-4 font-medium">Name</th>
                                <th className="py-2 pr-4 font-medium">Email</th>
                                <th className="py-2 font-medium">Created</th>
                            </tr>
                        </thead>
                        <tbody>
                            {users.data.map((user) => (
                                <tr key={user.id} className="border-t border-[#e3e3e0] dark:border-[#3E3E3A]">
                                    <td className="py-3 pr-4">
                                        <Link href={`/users/${user.id}`} className="font-medium hover:underline">
                                            {user.name}
                                        </Link>
                                    </td>
                                    <td className="py-3 pr-4">{user.email}</td>
                                    <td className="py-3 whitespace-nowrap">{user.created_at.slice(0, 10)}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            {users.last_page > 1 && (
                <nav aria-label="Pagination" className="flex items-center gap-4">
                    {users.prev_page_url && <Link href={users.prev_page_url}>Previous</Link>}
                    <span>
                        Page {users.current_page} of {users.last_page}
                    </span>
                    {users.next_page_url && <Link href={users.next_page_url}>Next</Link>}
                </nav>
            )}
        </AppLayout>
    );
}
