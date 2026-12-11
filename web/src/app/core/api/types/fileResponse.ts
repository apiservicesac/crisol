export type FileResponse = { kind: 'file'; blob: Blob; filename: string } | { kind: 'accepted'; jobId: number | null };
