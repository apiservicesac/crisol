/** What a file endpoint answers: the file, or `202 Accepted` with the print job that will make it, when it names one. */
export type FileResponse = { kind: 'file'; blob: Blob; filename: string } | { kind: 'accepted'; jobId: number | null };
