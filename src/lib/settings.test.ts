import { describe, expect, test } from 'vitest'
import { defaultSettings, parseTarget, toOptions } from './settings'

describe('toOptions', () => {
  test('compress passes the target only to videos', () => {
    const settings = { ...defaultSettings, targetMb: '25' }
    expect(toOptions(settings, 'video')).toEqual({ mode: 'compress', quality: 'balanced', targetBytes: 25_000_000 })
    expect(toOptions(settings, 'image')).toEqual({ mode: 'compress', quality: 'balanced' })
  })

  test('ignores targets that are not positive numbers', () => {
    for (const targetMb of ['', '0', '-3', 'abc']) {
      expect(toOptions({ ...defaultSettings, targetMb }, 'video').targetBytes).toBeUndefined()
    }
    expect(toOptions({ ...defaultSettings, targetMb: '1,5' }, 'video').targetBytes).toBe(1_500_000)
  })

  test('convert picks the format for the kind', () => {
    const settings = { ...defaultSettings, mode: 'convert' as const, maxEdge: 1920, outputDir: 'C:\\out' }
    expect(toOptions(settings, 'image')).toEqual({
      mode: 'convert', quality: 'balanced', format: 'jpg', maxEdge: 1920, outputDir: 'C:\\out',
    })
    expect(toOptions(settings, 'video').format).toBe('mp4')
  })
})

describe('parseTarget', () => {
  test('accepts a unit and either decimal mark', () => {
    for (const text of ['25', '25 MB', '25mb', ' 25 Mb ']) expect(parseTarget(text)).toBe(25_000_000)
    expect(parseTarget('2,5 MB')).toBe(2_500_000)
  })

  test('tells empty apart from unusable', () => {
    expect(parseTarget('  ')).toBeUndefined()
    for (const text of ['abc', '0', '-3', '25 GB']) expect(parseTarget(text)).toBeNull()
  })
})
