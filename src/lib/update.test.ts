import { describe, expect, test, vi } from 'vitest'
import { checkForUpdate, isNewer } from './update'

const answer = (body: unknown, ok = true) => vi.fn(async () => ({ ok, json: async () => body }) as Response)

describe('isNewer', () => {
  test('compares numbers, not text', () => {
    expect(isNewer('v0.10.0', '0.9.0')).toBe(true)
    expect(isNewer('1.0.0', '0.9.9')).toBe(true)
    expect(isNewer('v0.1.0', '0.1.0')).toBe(false)
    expect(isNewer('v0.1.0', '0.2.0')).toBe(false)
  })

  test('ignores tags that are not plain versions', () => {
    for (const tag of ['latest', 'v1', '2.0.0-beta.1', '']) expect(isNewer(tag, '0.1.0')).toBe(false)
  })
})

describe('checkForUpdate', () => {
  test('returns the version and what changed', async () => {
    const fetcher = answer({ tag_name: 'v0.2.0', body: '## Yenilikler\r\n- **Hız**', html_url: 'https://evil.example' })
    expect(await checkForUpdate('0.1.0', fetcher)).toEqual({ version: '0.2.0', notes: 'Yenilikler\n- Hız' })
    expect(fetcher).toHaveBeenCalledWith(
      'https://api.github.com/repos/umutlab/sikistir/releases/latest',
      expect.anything(),
    )
  })

  test('cuts very long notes', async () => {
    const update = await checkForUpdate('0.1.0', answer({ tag_name: 'v0.2.0', body: 'x'.repeat(50_000) }))
    expect(update!.notes.length).toBeLessThanOrEqual(2001)
  })

  test('stays quiet when there is nothing to say or nothing to read', async () => {
    expect(await checkForUpdate('0.2.0', answer({ tag_name: 'v0.2.0' }))).toBeNull()
    expect(await checkForUpdate('0.1.0', answer({ message: 'Not Found' }, false))).toBeNull()
    expect(await checkForUpdate('0.1.0', answer(null))).toBeNull()
    expect(await checkForUpdate('0.1.0', answer({ tag_name: 42 }))).toBeNull()
    const offline = vi.fn(async () => Promise.reject(new TypeError('offline')))
    expect(await checkForUpdate('0.1.0', offline)).toBeNull()
  })
})
