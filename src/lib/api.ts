import { getVersion } from '@tauri-apps/api/app'
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { open } from '@tauri-apps/plugin-dialog'
import { openUrl, revealItemInDir } from '@tauri-apps/plugin-opener'
import { checkForUpdate, DOWNLOAD_PAGE, type Update } from './update'

export type Kind = 'video' | 'image'
export type Mode = 'compress' | 'convert'
export type Quality = 'high' | 'balanced' | 'small'
export type Format = 'mp4' | 'webm' | 'mkv' | 'jpg' | 'png' | 'webp' | 'avif'

export type HwEncoder = 'nvenc' | 'amf' | 'qsv'

export type Options = {
  mode: Mode
  quality: Quality
  format?: Format
  targetBytes?: number
  maxEdge?: number
  outputDir?: string
  hardware?: HwEncoder
}

export type FileInfo = {
  path: string
  name: string
  kind: Kind | null
  bytes: number
  error: string | null
}

export type JobMessage = { id: number } & (
  | { type: 'progress'; percent: number }
  | { type: 'done'; path: string; before: number; after: number }
  | { type: 'notSmaller' }
  | { type: 'failed'; code: string; log: string }
  | { type: 'cancelled' }
)

export type Api = {
  inspect(paths: string[]): Promise<FileInfo[]>
  start(id: number, path: string, options: Options): Promise<void>
  cancel(id: number): Promise<void>
  reveal(path: string): Promise<void>
  pickFiles(): Promise<string[]>
  pickFolder(): Promise<string | null>
  /** The graphics card encoder that works here, if any. */
  hardware(): Promise<HwEncoder | null>
  checkUpdate(): Promise<Update | null>
  openDownloadPage(): Promise<void>
  onJob(handler: (message: JobMessage) => void): Promise<UnlistenFn>
  onDrop(handler: (paths: string[]) => void, hover: (over: boolean) => void): Promise<UnlistenFn>
}

export const tauriApi: Api = {
  inspect: (paths) => invoke('inspect', { paths }),
  start: (id, path, options) => invoke('start', { id, path, options }),
  cancel: (id) => invoke('cancel', { id }),
  reveal: (path) => revealItemInDir(path),
  pickFiles: async () => (await open({ multiple: true })) ?? [],
  pickFolder: () => open({ directory: true }),
  hardware: () => invoke('hardware_encoder'),
  checkUpdate: async () => checkForUpdate(await getVersion()),
  openDownloadPage: () => openUrl(DOWNLOAD_PAGE),
  onJob: (handler) => listen<JobMessage>('job', (event) => handler(event.payload)),
  onDrop: (handler, hover) =>
    getCurrentWindow().onDragDropEvent(({ payload }) => {
      if (payload.type === 'enter') hover(true)
      if (payload.type === 'leave') hover(false)
      if (payload.type === 'drop') {
        hover(false)
        handler(payload.paths)
      }
    }),
}
