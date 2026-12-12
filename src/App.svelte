<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { tauriApi, type Api, type HwEncoder } from './lib/api'
  import DropZone from './lib/components/DropZone.svelte'
  import Header from './lib/components/Header.svelte'
  import JobList from './lib/components/JobList.svelte'
  import Toolbar from './lib/components/Toolbar.svelte'
  import UpdateBanner from './lib/components/UpdateBanner.svelte'
  import type { Locale } from './lib/format'
  import { addFiles, applyEvent, isStartable, markQueued, type Job } from './lib/jobs'
  import { defaultSettings, parseTarget, toOptions, type Settings } from './lib/settings'
  import type { Update } from './lib/update'

  let { api = tauriApi }: { api?: Api } = $props()

  const stored = (key: string) => localStorage.getItem(key)
  const systemLocale: Locale = navigator.language.startsWith('tr') ? 'tr' : 'en'

  let jobs = $state.raw<Job[]>([])
  let settings = $state.raw<Settings>(defaultSettings)
  let locale = $state<Locale>((stored('locale') as Locale | null) ?? systemLocale)
  let over = $state(false)
  let update = $state.raw<Update | null>(null)
  let checksUpdates = $state(stored('updates') !== 'off')
  let encoder = $state<HwEncoder | null>(null)
  const badTarget = $derived(settings.mode === 'compress' && parseTarget(settings.targetMb) === null)
  // Starts from the clock so ids stay unique if the page is reloaded.
  let nextId = Date.now()

  $effect(() => {
    document.documentElement.lang = locale
  })

  async function add(paths: string[]) {
    if (paths.length === 0) return
    const infos = await api.inspect(paths)
    jobs = addFiles(jobs, infos)
  }

  async function run(job: Job) {
    if (!job.kind) return
    const id = nextId++
    jobs = markQueued(jobs, job.path, id)
    try {
      await api.start(id, job.path, toOptions(settings, job.kind, encoder))
    } catch (error) {
      jobs = applyEvent(jobs, { id, type: 'failed', code: String(error), log: '' })
    }
  }

  async function remove(job: Job) {
    jobs = jobs.filter((other) => other.path !== job.path)
    // The focused button is gone; without this the keyboard starts again from the top.
    await tick()
    document.querySelector<HTMLElement>('[data-pick]')?.focus()
  }

  /** A reload would forget the list while its jobs keep running. */
  function blockReload(event: KeyboardEvent) {
    const reload = event.key === 'F5' || ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'r')
    if (reload) event.preventDefault()
  }

  function toggleLanguage() {
    locale = locale === 'tr' ? 'en' : 'tr'
    localStorage.setItem('locale', locale)
  }

  async function lookForUpdate() {
    try {
      const found = await api.checkUpdate()
      // The user may have turned checks off while the answer was on its way.
      if (checksUpdates) update = found
    } catch (error) {
      console.warn(error)
    }
  }

  function toggleUpdates() {
    checksUpdates = !checksUpdates
    localStorage.setItem('updates', checksUpdates ? 'on' : 'off')
    if (checksUpdates) lookForUpdate()
    else update = null
  }

  function toggleTheme() {
    const root = document.documentElement
    const systemDark = window.matchMedia?.('(prefers-color-scheme: dark)').matches ?? false
    const current = root.dataset.theme ?? (systemDark ? 'dark' : 'light')
    root.dataset.theme = current === 'dark' ? 'light' : 'dark'
    localStorage.setItem('theme', root.dataset.theme)
  }

  onMount(() => {
    const theme = stored('theme')
    if (theme) document.documentElement.dataset.theme = theme
    // Without an answer the option simply stays hidden.
    api.hardware().then((found) => (encoder = found), console.warn)
    if (checksUpdates) lookForUpdate()
    const listeners = [
      api.onJob((message) => (jobs = applyEvent(jobs, message))),
      api.onDrop(add, (value) => (over = value)),
    ]
    return () => listeners.forEach((listener) => listener.then((unlisten) => unlisten()))
  })
</script>

<svelte:window onkeydown={blockReload} />

<Header {locale} {checksUpdates} onlanguage={toggleLanguage} ontheme={toggleTheme} onupdates={toggleUpdates} />

{#if update}
  <UpdateBanner
    {update}
    {locale}
    ondownload={() => api.openDownloadPage().catch(console.warn)}
    ondismiss={() => (update = null)}
  />
{/if}

<main>
  <DropZone {locale} {over} compact={jobs.length > 0} onpick={async () => add(await api.pickFiles())} />
  {#if jobs.length > 0}
    <JobList
      {jobs}
      {locale}
      oncancel={(job) => api.cancel(job.id!)}
      onremove={remove}
      onretry={run}
      onreveal={(path) => api.reveal(path)}
      blocked={badTarget}
    />
  {/if}
</main>

<Toolbar
  {settings}
  {jobs}
  {locale}
  {encoder}
  onchange={(change) => (settings = { ...settings, ...change })}
  onfolder={async () => {
    const folder = await api.pickFolder()
    if (folder) settings = { ...settings, outputDir: folder }
  }}
  onstart={() => jobs.filter(isStartable).forEach(run)}
/>
