import { describe, expect, test } from 'vitest'
import type { FileInfo } from './api'
import { addFiles, applyEvent, markQueued, type Job } from './jobs'

const info = (path: string, error: string | null = null): FileInfo => ({
  path,
  name: path,
  kind: error ? null : 'video',
  bytes: 100,
  error,
})

const running = (): Job[] => markQueued(addFiles([], [info('a.mp4')]), 'a.mp4', 1)

describe('addFiles', () => {
  test('skips paths already listed, including repeats in one drop', () => {
    const first = addFiles([], [info('a.mp4'), info('a.mp4')])
    const second = addFiles(first, [info('a.mp4'), info('b.mp4')])
    expect(second.map((job) => job.path)).toEqual(['a.mp4', 'b.mp4'])
    expect(first).toHaveLength(1)
  })

  test('adding a finished file again makes it ready for new settings', () => {
    for (const message of [
      { id: 1, type: 'notSmaller' },
      { id: 1, type: 'cancelled' },
      { id: 1, type: 'done', path: 'a-kucuk.mp4', before: 100, after: 50 },
    ] as const) {
      const again = addFiles(applyEvent(running(), message), [info('a.mp4')])
      expect(again).toHaveLength(1)
      expect(again[0]).toMatchObject({ status: 'ready' })
      expect(again[0].result).toBeUndefined()
    }
    expect(addFiles(running(), [info('a.mp4')])[0].status).toBe('queued')
  })

  test('shows unusable files as failed', () => {
    const [job] = addFiles([], [info('a.pdf', 'unsupported')])
    expect(job).toMatchObject({ status: 'failed', errorCode: 'unsupported' })
  })
})

describe('applyEvent', () => {
  test('returns new data and leaves the input alone', () => {
    const before = running()
    const after = applyEvent(before, { id: 1, type: 'progress', percent: 40 })
    expect(after[0]).toMatchObject({ status: 'running', percent: 40 })
    expect(before[0]).toMatchObject({ status: 'queued', percent: 0 })
  })

  test('ignores ids it does not know', () => {
    const jobs = running()
    expect(applyEvent(jobs, { id: 99, type: 'cancelled' })).toEqual(jobs)
  })

  test('records each way a job can end', () => {
    const done = applyEvent(running(), { id: 1, type: 'done', path: 'o.mp4', before: 9, after: 3 })
    expect(done[0]).toMatchObject({ status: 'done', result: { path: 'o.mp4', before: 9, after: 3 } })
    expect(applyEvent(running(), { id: 1, type: 'notSmaller' })[0].status).toBe('notSmaller')
    expect(applyEvent(running(), { id: 1, type: 'cancelled' })[0].status).toBe('cancelled')
    const failed = applyEvent(running(), { id: 1, type: 'failed', code: 'ffmpeg', log: 'boom' })
    expect(failed[0]).toMatchObject({ status: 'failed', errorCode: 'ffmpeg', log: 'boom' })
  })
})

describe('markQueued', () => {
  test('clears the outcome of an earlier attempt', () => {
    const failed = applyEvent(running(), { id: 1, type: 'failed', code: 'ffmpeg', log: 'boom' })
    const again = markQueued(failed, 'a.mp4', 2)[0]
    expect(again).toMatchObject({ id: 2, status: 'queued', percent: 0 })
    expect(again.errorCode).toBeUndefined()
    expect(again.log).toBeUndefined()
  })
})
