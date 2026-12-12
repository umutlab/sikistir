/** Where new versions are published. */
const REPOSITORY = 'umutlab/sikistir'
const LATEST = `https://api.github.com/repos/${REPOSITORY}/releases/latest`
/** Fixed here and allowed by name in the capabilities; never taken from a response. */
export const DOWNLOAD_PAGE = `https://github.com/${REPOSITORY}/releases/latest`

const NOTES_LIMIT = 2000
const TIMEOUT_MS = 10_000

export type Update = { version: string; notes: string }

function parts(version: string): number[] | null {
  const match = /^v?(\d+)\.(\d+)\.(\d+)$/.exec(version)
  return match && match.slice(1).map(Number)
}

export function isNewer(tag: string, current: string): boolean {
  const [next, now] = [parts(tag), parts(current)]
  if (!next || !now) return false
  const differs = next.findIndex((value, i) => value !== now[i])
  return differs >= 0 && next[differs] > now[differs]
}

/** Release notes as readable plain text: no heading marks or bold stars. */
function plain(notes: string): string {
  const text = notes.replace(/\r\n/g, '\n').replace(/^#+ */gm, '').replace(/\*\*/g, '').trim()
  return text.length > NOTES_LIMIT ? `${text.slice(0, NOTES_LIMIT)}…` : text
}

/** The newer release, or null. Being offline or unpublished is normal, so nothing is thrown. */
export async function checkForUpdate(current: string, fetcher: typeof fetch = fetch): Promise<Update | null> {
  try {
    const response = await fetcher(LATEST, {
      headers: { accept: 'application/vnd.github+json' },
      signal: AbortSignal.timeout(TIMEOUT_MS),
    })
    if (!response.ok) return null
    const release = (await response.json()) as { tag_name?: unknown; body?: unknown } | null
    const tag = release?.tag_name
    if (typeof tag !== 'string' || !isNewer(tag, current)) return null
    const notes = typeof release?.body === 'string' ? plain(release.body) : ''
    return { version: tag.replace(/^v/, ''), notes }
  } catch (error) {
    console.warn(error)
    return null
  }
}
