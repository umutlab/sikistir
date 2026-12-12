import { fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { beforeEach, describe, expect, test, vi } from 'vitest'
import App from './App.svelte'
import type { Api, FileInfo, JobMessage } from './lib/api'

const kinds: Record<string, FileInfo['kind']> = { mp4: 'video', webm: 'video', png: 'image', jpg: 'image' }

function fakeApi(encoder: 'nvenc' | null = null, update: { version: string; notes: string } | null = null) {
  let send: (message: JobMessage) => void = () => {}
  let drop: (paths: string[]) => void = () => {}
  const started: { id: number; path: string }[] = []
  const api: Api = {
    inspect: vi.fn(async (paths: string[]) =>
      paths.map((path) => {
        const kind = kinds[path.split('.').pop()!] ?? null
        return { path, name: path, kind, bytes: 4_200_000, error: kind ? null : 'unsupported' }
      }),
    ),
    start: vi.fn(async (id, path) => void started.push({ id, path })),
    cancel: vi.fn(async () => {}),
    reveal: vi.fn(async () => {}),
    pickFiles: vi.fn(async () => ['film.mp4']),
    pickFolder: vi.fn(async () => 'C:\\out'),
    hardware: vi.fn(async () => encoder),
    checkUpdate: vi.fn(async () => update),
    openDownloadPage: vi.fn(async () => {}),
    onJob: vi.fn(async (handler) => ((send = handler), () => {})),
    onDrop: vi.fn(async (handler) => ((drop = handler), () => {})),
  }
  return { api, started, send: (m: JobMessage) => send(m), drop: (p: string[]) => drop(p) }
}

const button = (name: string | RegExp) => screen.getByRole('button', { name })

async function withFiles(...paths: string[]) {
  const fake = fakeApi()
  render(App, { api: fake.api })
  await waitFor(() => expect(fake.api.onDrop).toHaveBeenCalled())
  fake.drop(paths)
  await screen.findByText(paths[0])
  return fake
}

beforeEach(() => {
  localStorage.clear()
  localStorage.setItem('locale', 'tr')
})

describe('App', () => {
  test('cannot start with an empty list', () => {
    render(App, { api: fakeApi().api })
    expect(button('Başlat')).toBeDisabled()
  })

  test('runs a dropped file and shows progress and the saving', async () => {
    const fake = await withFiles('film.mp4')
    await fireEvent.click(button('Başlat'))
    expect(fake.started).toHaveLength(1)
    const { id } = fake.started[0]

    fake.send({ id, type: 'progress', percent: 62 })
    const bar = await screen.findByRole('progressbar')
    expect(bar.getAttribute('aria-valuenow')).toBe('62')
    await fireEvent.click(button('İptal et: film.mp4'))
    expect(fake.api.cancel).toHaveBeenCalledWith(id)

    fake.send({ id, type: 'done', path: 'film-kucuk.mp4', before: 4_200_000, after: 1_100_000 })
    await screen.findByText(/4,2 MB → 1,1 MB/)
    expect(screen.getByText(/%74/)).toBeTruthy()
    await fireEvent.click(button('Klasörde göster: film.mp4'))
    expect(fake.api.reveal).toHaveBeenCalledWith('film-kucuk.mp4')
  })

  test('a failure is announced and can be retried', async () => {
    const fake = await withFiles('film.mp4')
    await fireEvent.click(button('Başlat'))
    fake.send({ id: fake.started[0].id, type: 'failed', code: 'ffmpeg', log: 'boom' })
    expect((await screen.findByRole('alert')).textContent).toContain('İşlem tamamlanamadı.')
    expect(screen.getByText('boom')).toBeTruthy()
    await fireEvent.click(button('Tekrar dene'))
    expect(fake.started).toHaveLength(2)
    expect(fake.started[1].id).not.toBe(fake.started[0].id)
  })

  test('a rejected start is shown on the row', async () => {
    const fake = await withFiles('film.mp4')
    vi.mocked(fake.api.start).mockRejectedValueOnce('unreadable')
    await fireEvent.click(button('Başlat'))
    expect((await screen.findByRole('alert')).textContent).toContain('Dosya açılamadı')
  })

  test('unsupported files explain themselves and are not started', async () => {
    await withFiles('notes.pdf')
    expect(screen.getByRole('alert').textContent).toContain('desteklenmiyor')
    expect(screen.queryByRole('button', { name: 'Tekrar dene' })).toBeNull()
    expect(button('Başlat')).toBeDisabled()
  })

  test('the target field appears only when compressing a video', async () => {
    const photos = await withFiles('a.jpg')
    expect(screen.queryByLabelText('Hedef video boyutu (MB)')).toBeNull()
    photos.drop(['film.mp4'])
    await screen.findByLabelText('Hedef video boyutu (MB)')
    await fireEvent.click(screen.getByLabelText('Dönüştür'))
    expect(screen.queryByLabelText('Hedef video boyutu (MB)')).toBeNull()
  })

  test('an unusable target blocks Start and says why', async () => {
    await withFiles('film.mp4')
    const field = screen.getByLabelText('Hedef video boyutu (MB)')
    await fireEvent.input(field, { target: { value: 'küçük olsun' } })
    expect(screen.getByRole('alert').textContent).toContain('Sayı girin')
    expect(button('Başlat')).toBeDisabled()
    await fireEvent.input(field, { target: { value: '25 MB' } })
    expect(screen.queryByRole('alert')).toBeNull()
    expect(button('Başlat')).not.toHaveProperty('disabled', true)
  })

  test('the graphics card is offered only when one works, and is off by default', async () => {
    await withFiles('film.mp4')
    expect(screen.queryByLabelText(/Ekran kartını kullan/)).toBeNull()
  })

  test('turning the graphics card on reaches the job', async () => {
    const fake = fakeApi('nvenc')
    render(App, { api: fake.api })
    await waitFor(() => expect(fake.api.onDrop).toHaveBeenCalled())
    fake.drop(['film.mp4'])
    const box = await screen.findByLabelText(/Ekran kartını kullan/)
    expect((box as HTMLInputElement).checked).toBe(false)
    await fireEvent.click(box)
    await fireEvent.click(button('Başlat'))
    expect(fake.api.start).toHaveBeenCalledWith(expect.any(Number), 'film.mp4', expect.objectContaining({ hardware: 'nvenc' }))
  })

  test('the graphics card is not offered when every video stays WebM', async () => {
    const fake = fakeApi('nvenc')
    render(App, { api: fake.api })
    await waitFor(() => expect(fake.api.onDrop).toHaveBeenCalled())
    fake.drop(['klip.webm'])
    await screen.findByText('klip.webm')
    expect(screen.queryByLabelText(/Ekran kartını kullan/)).toBeNull()
    fake.drop(['film.mp4'])
    await screen.findByLabelText(/Ekran kartını kullan/)
  })

  const release = { version: '0.2.0', notes: '- Daha hızlı\n<img src=x>' }

  test('a new version is announced with what changed, as plain text', async () => {
    const fake = fakeApi(null, release)
    const { container } = render(App, { api: fake.api })
    await screen.findByText('Yeni sürüm hazır: 0.2.0')
    expect(screen.getByText(/Daha hızlı/).textContent).toContain('<img src=x>')
    expect(container.querySelector('img')).toBeNull()
    await fireEvent.click(button('İndirme sayfasını aç'))
    expect(fake.api.openDownloadPage).toHaveBeenCalled()
    await fireEvent.click(button('Sonra'))
    expect(screen.queryByText(/Yeni sürüm hazır/)).toBeNull()
  })

  test('update checks can be turned off and on, and the choice is remembered', async () => {
    const first = fakeApi(null, release)
    const view = render(App, { api: first.api })
    await screen.findByText(/Yeni sürüm hazır/)
    await fireEvent.click(button('Yeni sürümleri denetle'))
    expect(screen.queryByText(/Yeni sürüm hazır/)).toBeNull()
    expect(localStorage.getItem('updates')).toBe('off')
    view.unmount()

    const second = fakeApi(null, release)
    render(App, { api: second.api })
    expect(second.api.checkUpdate).not.toHaveBeenCalled()
    await fireEvent.click(button('Yeni sürümleri denetle'))
    await screen.findByText(/Yeni sürüm hazır/)
  })

  test('retry cannot ignore an unusable target', async () => {
    const fake = await withFiles('film.mp4')
    await fireEvent.click(button('Başlat'))
    fake.send({ id: fake.started[0].id, type: 'failed', code: 'targetTooSmall', log: '' })
    await screen.findByRole('button', { name: 'Tekrar dene' })
    await fireEvent.input(screen.getByLabelText('Hedef video boyutu (MB)'), { target: { value: 'az' } })
    expect(button('Tekrar dene')).toBeDisabled()
  })

  test('says so when the saved file cannot be shown any more', async () => {
    const fake = await withFiles('film.mp4')
    vi.mocked(fake.api.reveal).mockRejectedValueOnce('gone')
    await fireEvent.click(button('Başlat'))
    fake.send({ id: fake.started[0].id, type: 'done', path: 'x.mp4', before: 2, after: 1 })
    await fireEvent.click(await screen.findByRole('button', { name: 'Klasörde göster: film.mp4' }))
    expect((await screen.findByRole('alert')).textContent).toContain('bulunamadı')
  })

  test('finishing keeps focus and announces through the same element', async () => {
    const fake = await withFiles('film.mp4')
    await fireEvent.click(button('Başlat'))
    const region = document.querySelector('li [aria-live]')!
    const cancel = button('İptal et: film.mp4')
    cancel.focus()
    fake.send({ id: fake.started[0].id, type: 'notSmaller' })
    await screen.findByText(/Daha fazla küçülmedi/)
    expect(document.querySelector('li [aria-live]')).toBe(region)
    expect(button('Listeden kaldır: film.mp4')).toBe(cancel)
    expect(document.activeElement).toBe(cancel)
  })

  test('removing a row leaves focus on the file picker', async () => {
    await withFiles('film.mp4')
    await fireEvent.click(button('Listeden kaldır: film.mp4'))
    await waitFor(() => expect(document.activeElement).toBe(button('Dosya seç')))
  })

  test('the page cannot be reloaded from the keyboard while jobs may be running', () => {
    render(App, { api: fakeApi().api })
    for (const init of [{ key: 'F5' }, { key: 'r', ctrlKey: true }, { key: 'R', ctrlKey: true, shiftKey: true }]) {
      const event = new KeyboardEvent('keydown', { ...init, cancelable: true, bubbles: true })
      document.body.dispatchEvent(event)
      expect(event.defaultPrevented).toBe(true)
    }
  })

  test('warns that PNG shrinks little and metadata may be lost', async () => {
    await withFiles('a.png')
    expect(screen.getByText(/PNG kayıpsızdır/)).toBeTruthy()
    expect(screen.getByText(/konum bilgisi/)).toBeTruthy()
  })

  test('files can be picked, removed and saved to a chosen folder', async () => {
    const fake = fakeApi()
    render(App, { api: fake.api })
    await fireEvent.click(button('Dosya seç'))
    await screen.findByText('film.mp4')
    await fireEvent.click(button('Klasör seç'))
    await screen.findByText('C:\\out')
    await fireEvent.click(button('Başlat'))
    expect(fake.api.start).toHaveBeenCalledWith(expect.any(Number), 'film.mp4', expect.objectContaining({ outputDir: 'C:\\out' }))
    fake.send({ id: fake.started[0].id, type: 'notSmaller' })
    await screen.findByText(/Daha fazla küçülmedi/)
    await fireEvent.click(button('Listeden kaldır: film.mp4'))
    expect(screen.queryByText('film.mp4')).toBeNull()
  })

  test('language and theme can be switched and are remembered', async () => {
    render(App, { api: fakeApi().api })
    await fireEvent.click(button('Switch to English'))
    expect(button('Start')).toBeTruthy()
    expect(localStorage.getItem('locale')).toBe('en')
    await fireEvent.click(button('Change theme'))
    expect(['light', 'dark']).toContain(document.documentElement.dataset.theme)
    expect(localStorage.getItem('theme')).toBe(document.documentElement.dataset.theme)
  })
})
