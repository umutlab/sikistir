import type { FileInfo, JobMessage, Kind } from './api'

export type Status =
  | 'ready'
  | 'queued'
  | 'running'
  | 'done'
  | 'notSmaller'
  | 'failed'
  | 'cancelled'

export type Job = {
  id?: number
  path: string
  name: string
  kind: Kind | null
  bytes: number
  status: Status
  percent: number
  result?: { path: string; before: number; after: number }
  errorCode?: string
  log?: string
}

const FINISHED: Status[] = ['done', 'notSmaller', 'cancelled']

/** Adding a file that already finished lists it afresh, ready for other settings. */
export function addFiles(jobs: Job[], infos: FileInfo[]): Job[] {
  const rows = new Map(jobs.map((job) => [job.path, job]))
  const seen = new Set<string>()
  for (const { path, name, kind, bytes, error } of infos) {
    const existing = rows.get(path)
    if (seen.has(path) || (existing && !FINISHED.includes(existing.status))) continue
    seen.add(path)
    const base = { path, name, kind, bytes, percent: 0 }
    rows.set(path, error ? { ...base, status: 'failed', errorCode: error } : { ...base, status: 'ready' })
  }
  return [...rows.values()]
}

/** A fresh attempt: whatever the previous one reported is dropped. */
export function markQueued(jobs: Job[], path: string, id: number): Job[] {
  return jobs.map((job) => {
    if (job.path !== path) return job
    const { name, kind, bytes } = job
    return { id, path, name, kind, bytes, status: 'queued', percent: 0 }
  })
}

function update(job: Job, message: JobMessage): Job {
  switch (message.type) {
    case 'progress':
      return { ...job, status: 'running', percent: message.percent }
    case 'done': {
      const { path, before, after } = message
      return { ...job, status: 'done', percent: 100, result: { path, before, after } }
    }
    case 'notSmaller':
      return { ...job, status: 'notSmaller', percent: 100 }
    case 'failed':
      return { ...job, status: 'failed', errorCode: message.code, log: message.log }
    case 'cancelled':
      return { ...job, status: 'cancelled', percent: 0 }
  }
}

export function applyEvent(jobs: Job[], message: JobMessage): Job[] {
  return jobs.map((job) => (job.id === message.id ? update(job, message) : job))
}

export const isActive = (job: Job): boolean => job.status === 'queued' || job.status === 'running'

/** Files that pressing Start would process. */
export const isStartable = (job: Job): boolean =>
  job.kind !== null && (job.status === 'ready' || job.status === 'cancelled')
