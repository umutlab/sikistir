import type { Format, HwEncoder, Kind, Mode, Options, Quality } from './api'

export type Settings = {
  mode: Mode
  quality: Quality
  videoFormat: Format
  imageFormat: Format
  targetMb: string
  maxEdge: number
  outputDir: string | null
  useHardware: boolean
}

export const defaultSettings: Settings = {
  mode: 'compress',
  quality: 'balanced',
  videoFormat: 'mp4',
  imageFormat: 'jpg',
  targetMb: '',
  maxEdge: 0,
  outputDir: null,
  useHardware: false,
}

/** Bytes for "25", "2,5 MB" and the like; undefined when empty, null when unusable. */
export function parseTarget(text: string): number | null | undefined {
  if (!text.trim()) return undefined
  const number = text.trim().replace(/\s*mb$/i, '')
  // "1.500" may mean fifteen hundred or one and a half, so it is asked again.
  if (/^\d+[.,]\d{3}$/.test(number)) return null
  const megabytes = Number(number.replace(',', '.'))
  return Number.isFinite(megabytes) && megabytes > 0 ? Math.round(megabytes * 1_000_000) : null
}

export function toOptions(settings: Settings, kind: Kind, encoder: HwEncoder | null = null): Options {
  const { mode, quality, maxEdge, outputDir } = settings
  const options: Options = { mode, quality }
  if (mode === 'convert') {
    options.format = kind === 'video' ? settings.videoFormat : settings.imageFormat
  } else if (kind === 'video') {
    const bytes = parseTarget(settings.targetMb)
    if (bytes) options.targetBytes = bytes
  }
  // A target size needs the processor's two passes, and WebM has no card encoder here.
  const usable = kind === 'video' && options.targetBytes === undefined && options.format !== 'webm'
  if (settings.useHardware && encoder && usable) options.hardware = encoder
  if (maxEdge > 0) options.maxEdge = maxEdge
  if (outputDir) options.outputDir = outputDir
  return options
}
