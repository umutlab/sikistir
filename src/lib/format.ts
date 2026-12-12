export type Locale = 'tr' | 'en'

const UNITS = ['B', 'KB', 'MB', 'GB']

/** Decimal units: 1 MB is 1,000,000 bytes, matching the target-size field. */
export function formatBytes(bytes: number, locale: Locale): string {
  let value = bytes
  let unit = 0
  while (value >= 1000 && unit < UNITS.length - 1) {
    value /= 1000
    unit += 1
  }
  const number = new Intl.NumberFormat(locale, { maximumFractionDigits: value < 10 ? 1 : 0 })
  return `${number.format(value)} ${UNITS[unit]}`
}

export function savedPercent(before: number, after: number): number {
  return before > 0 ? Math.round((1 - after / before) * 100) : 0
}
