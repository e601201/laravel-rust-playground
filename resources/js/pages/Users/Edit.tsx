import UserForm from '../../components/UserForm';
import AppLayout from '../../layouts/AppLayout';
import type { User } from '../../types/user';

interface Props {
    user: User;
}

export default function Edit({ user }: Props) {
    return (
        <AppLayout title="Edit user">
            <UserForm user={user} />
        </AppLayout>
    );
}
