import type { Format, Kind, Mode, Options, Quality } from './api'

export type Settings = {
  mode: Mode
  quality: Quality
  videoFormat: Format
  imageFormat: Format
  targetMb: string
  maxEdge: number
  outputDir: string | null
}

export const defaultSettings: Settings = {
  mode: 'compress',
  quality: 'balanced',
  videoFormat: 'mp4',
  imageFormat: 'jpg',
  targetMb: '',
  maxEdge: 0,
  outputDir: null,
}

/** Bytes for "25", "2,5 MB" and the like; undefined when empty, null when unusable. */
export function parseTarget(text: string): number | null | undefined {
  if (!text.trim()) return undefined
  const megabytes = Number(text.trim().replace(/\s*mb$/i, '').replace(',', '.'))
  return Number.isFinite(megabytes) && megabytes > 0 ? Math.round(megabytes * 1_000_000) : null
}

export function toOptions(settings: Settings, kind: Kind): Options {
  const { mode, quality, maxEdge, outputDir } = settings
  const options: Options = { mode, quality }
  if (mode === 'convert') {
    options.format = kind === 'video' ? settings.videoFormat : settings.imageFormat
  } else if (kind === 'video') {
    const bytes = parseTarget(settings.targetMb)
    if (bytes) options.targetBytes = bytes
  }
  if (maxEdge > 0) options.maxEdge = maxEdge
  if (outputDir) options.outputDir = outputDir
  return options
}
