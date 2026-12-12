import { describe, expect, test } from 'vitest'
import { formatBytes, savedPercent } from './format'

describe('formatBytes', () => {
  test('uses decimal units and the locale separator', () => {
    expect(formatBytes(4_200_000, 'tr')).toBe('4,2 MB')
    expect(formatBytes(4_200_000, 'en')).toBe('4.2 MB')
    expect(formatBytes(480_000_000, 'tr')).toBe('480 MB')
    expect(formatBytes(900, 'en')).toBe('900 B')
    expect(formatBytes(1_500_000_000, 'en')).toBe('1.5 GB')
  })
})

describe('savedPercent', () => {
  test('is the share of the original that went away', () => {
    expect(savedPercent(4_200_000, 1_100_000)).toBe(74)
    expect(savedPercent(0, 10)).toBe(0)
  })
})
