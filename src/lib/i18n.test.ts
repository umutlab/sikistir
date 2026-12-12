import { describe, expect, test } from 'vitest'
import { errorKey, messages, t } from './i18n'

const codes = ['unsupported', 'unreadable', 'noDuration', 'targetTooSmall', 'ffmpeg', 'io', 'animated']

describe('translations', () => {
  test('both languages have the same keys and no blanks', () => {
    expect(Object.keys(messages.en).sort()).toEqual(Object.keys(messages.tr).sort())
    for (const text of [...Object.values(messages.tr), ...Object.values(messages.en)]) {
      expect(text.trim()).not.toBe('')
    }
  })

  test('every error code has its own message', () => {
    for (const code of codes) {
      expect(errorKey(code)).not.toBe('error.unknown')
      expect(t(errorKey(code), 'tr')).not.toBe(t(errorKey(code), 'en'))
    }
    expect(errorKey('something new')).toBe('error.unknown')
  })
})
