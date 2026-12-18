export interface AuthUser {
    id: number;
    name: string;
    email: string;
}

export interface SharedAuthProps {
    name?: string;
    auth: {
        user: AuthUser | null;
    };
    status?: string | null;
    [key: string]: unknown;
}
