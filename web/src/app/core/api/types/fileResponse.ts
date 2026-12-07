/** What a file endpoint answers: the file, or `202 Accepted` with a body (a job that will make it). */
export type FileResponse = { kind: 'file'; blob: Blob; filename: string } | { kind: 'accepted'; body: unknown };
