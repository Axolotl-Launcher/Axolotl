export type OptionalFilesState<File> =
    { status: 'loading' } | { status: 'failed' } | { status: 'ready'; files: File[] }

export async function loadOptionalFiles<File>(
    states: Map<string, OptionalFilesState<File>>,
    jobId: string,
    read: () => Promise<File[]>,
    retry = false,
) {
    const current = states.get(jobId)
    if (retry ? current?.status !== 'failed' : current !== undefined) return

    const pending: OptionalFilesState<File> = { status: 'loading' }
    states.set(jobId, pending)
    try {
        const files = await read()
        if (states.get(jobId) === pending) states.set(jobId, { status: 'ready', files })
    } catch {
        if (states.get(jobId) === pending) states.set(jobId, { status: 'failed' })
    }
}
