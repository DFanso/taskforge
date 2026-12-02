import '@inertiajs/core';

import type { User } from '@/types';

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: {
            toast?: string;
        };
        sharedPageProps: {
            name: string;
            auth: { user: User | null };
        };
    }
}
