import assert from 'node:assert/strict'
import test from 'node:test'

import { loadOptionalFiles, type OptionalFilesState } from './optional-files-loader.ts'

test('only explicit retry recovers a failed file-list request', async () => {
    const states = new Map<string, OptionalFilesState<string>>()
    let requests = 0
    const read = async () => {
        requests++
        if (requests === 1) throw new Error('temporary read failure')
        return ['optional-file']
    }

    await loadOptionalFiles(states, 'job', read)
    assert.deepEqual(states.get('job'), { status: 'failed' })
    await loadOptionalFiles(states, 'job', read)
    assert.equal(requests, 1)

    const retry = loadOptionalFiles(states, 'job', read, true)
    assert.deepEqual(states.get('job'), { status: 'loading' })
    await loadOptionalFiles(states, 'job', read, true)
    assert.equal(requests, 2)
    await retry
    assert.deepEqual(states.get('job'), { status: 'ready', files: ['optional-file'] })
})

test('an empty successful list is ready; other jobs stay independent', async () => {
    const states = new Map<string, OptionalFilesState<string>>()
    await loadOptionalFiles(states, 'first', async () => [])
    await loadOptionalFiles(states, 'second', async () => {
        throw new Error('not available')
    })
    assert.deepEqual(states.get('first'), { status: 'ready', files: [] })
    assert.deepEqual(states.get('second'), { status: 'failed' })
})

test('a late response cannot overwrite a newer load after the job leaves selection', async () => {
    const states = new Map<string, OptionalFilesState<string>>()
    let complete!: (files: string[]) => void
    const pending = loadOptionalFiles(
        states,
        'job',
        () =>
            new Promise((resolve) => {
                complete = resolve
            }),
    )
    states.delete('job')
    await loadOptionalFiles(states, 'job', async () => ['current'])
    complete(['stale'])
    await pending
    assert.deepEqual(states.get('job'), { status: 'ready', files: ['current'] })
})
