<script lang="ts">
  import type { Format, HwEncoder, Mode, Quality } from '../api'
  import type { Locale } from '../format'
  import { t } from '../i18n'
  import { isStartable, type Job } from '../jobs'
  import { parseTarget, type Settings } from '../settings'

  type Props = {
    settings: Settings
    jobs: Job[]
    locale: Locale
    encoder: HwEncoder | null
    onchange: (change: Partial<Settings>) => void
    onfolder: () => void
    onstart: () => void
  }
  let { settings, jobs, locale, encoder, onchange, onfolder, onstart }: Props = $props()

  const modes: Mode[] = ['compress', 'convert']
  const qualities: Quality[] = ['high', 'balanced', 'small']
  const videoFormats: Format[] = ['mp4', 'webm', 'mkv']
  const imageFormats: Format[] = ['jpg', 'png', 'webp', 'avif']
  const edges = [3840, 1920, 1280]

  const hasVideo = $derived(jobs.some((job) => job.kind === 'video'))
  const hasImage = $derived(jobs.some((job) => job.kind === 'image'))
  const writesPng = $derived(
    settings.mode === 'compress'
      ? jobs.some((job) => job.kind === 'image' && job.name.toLowerCase().endsWith('.png'))
      : hasImage && settings.imageFormat === 'png',
  )
  const badTarget = $derived(
    settings.mode === 'compress' && hasVideo && parseTarget(settings.targetMb) === null,
  )
  // Card encoders here write H.264, which a WebM file cannot hold.
  const writesH264 = $derived(
    settings.mode === 'convert'
      ? hasVideo && settings.videoFormat !== 'webm'
      : jobs.some((job) => job.kind === 'video' && !job.name.toLowerCase().endsWith('.webm')),
  )
  const offerHardware = $derived(encoder !== null && writesH264)
  const cardIgnored = $derived(
    offerHardware && settings.useHardware && settings.mode === 'compress' && !!parseTarget(settings.targetMb),
  )
  const value = (event: Event) => (event.currentTarget as HTMLInputElement | HTMLSelectElement).value
</script>

<footer>
  {#if writesPng}<p class="note">{t('note.png', locale)}</p>{/if}
  {#if hasImage}<p class="note">{t('note.metadata', locale)}</p>{/if}

  {#if badTarget}<p class="note bad" role="alert">{t('target.invalid', locale)}</p>{/if}

  {#if cardIgnored}<p class="note">{t('hardware.ignored', locale)}</p>{/if}

  {#if offerHardware}
    <label class="check">
      <input
        type="checkbox"
        checked={settings.useHardware}
        onchange={(e) => onchange({ useHardware: e.currentTarget.checked })}
      />
      <span>{t('hardware.label', locale)}</span>
    </label>
  {/if}

  <div class="fields">
    <fieldset>
      <legend>{t('action.label', locale)}</legend>
      <div class="segmented">
        {#each modes as mode (mode)}
          <label>
            <input type="radio" name="mode" checked={settings.mode === mode} onchange={() => onchange({ mode })} />
            <span>{t(`action.${mode}`, locale)}</span>
          </label>
        {/each}
      </div>
    </fieldset>

    <label class="field">
      <span>{t('quality.label', locale)}</span>
      <select value={settings.quality} onchange={(e) => onchange({ quality: value(e) as Quality })}>
        {#each qualities as quality (quality)}
          <option value={quality}>{t(`quality.${quality}`, locale)}</option>
        {/each}
      </select>
    </label>

    {#if settings.mode === 'convert' && hasVideo}
      <label class="field">
        <span>{t('format.video', locale)}</span>
        <select value={settings.videoFormat} onchange={(e) => onchange({ videoFormat: value(e) as Format })}>
          {#each videoFormats as format (format)}<option value={format}>{format.toUpperCase()}</option>{/each}
        </select>
      </label>
    {/if}
    {#if settings.mode === 'convert' && hasImage}
      <label class="field">
        <span>{t('format.image', locale)}</span>
        <select value={settings.imageFormat} onchange={(e) => onchange({ imageFormat: value(e) as Format })}>
          {#each imageFormats as format (format)}<option value={format}>{format.toUpperCase()}</option>{/each}
        </select>
      </label>
    {/if}
    {#if settings.mode === 'compress' && hasVideo}
      <label class="field">
        <span>{t('target.label', locale)}</span>
        <input
          type="text"
          inputmode="decimal"
          size="12"
          aria-invalid={badTarget}
          placeholder={t('target.placeholder', locale)}
          value={settings.targetMb}
          oninput={(e) => onchange({ targetMb: value(e) })}
        />
      </label>
    {/if}

    <label class="field">
      <span>{t('edge.label', locale)}</span>
      <select value={String(settings.maxEdge)} onchange={(e) => onchange({ maxEdge: Number(value(e)) })}>
        <option value="0">{t('edge.none', locale)}</option>
        {#each edges as edge (edge)}<option value={String(edge)}>{edge} px</option>{/each}
      </select>
    </label>
  </div>

  <div class="actions">
    <span class="output-label">{t('output.label', locale)}:</span>
    <span class="output" title={settings.outputDir ?? ''}>{settings.outputDir ?? t('output.beside', locale)}</span>
    <button class="secondary" onclick={onfolder}>{t('output.choose', locale)}</button>
    {#if settings.outputDir}
      <button class="ghost" onclick={() => onchange({ outputDir: null })}>{t('output.beside', locale)}</button>
    {/if}
    <button class="primary" disabled={badTarget || !jobs.some(isStartable)} onclick={onstart}>{t('button.start', locale)}</button>
  </div>
</footer>

<style>
  footer {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 16px;
    border-top: 1px solid var(--border);
    background: var(--surface);
  }
  .note {
    margin: 0;
    color: var(--muted);
    font-size: 0.8125rem;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 24px;
    cursor: pointer;
  }
  .note.bad {
    color: var(--danger);
  }
  .fields,
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 10px;
  }
  .actions {
    align-items: center;
  }
  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
  }
  legend,
  .field > span {
    display: block;
    margin-bottom: 2px;
    padding: 0;
    color: var(--muted);
    font-size: 0.75rem;
  }
  .segmented {
    display: flex;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    overflow: hidden;
  }
  .segmented input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }
  .segmented span {
    display: block;
    padding: 6px 14px;
    cursor: pointer;
  }
  .segmented input:checked + span {
    background: var(--primary);
    color: var(--on-primary);
  }
  .segmented input:focus-visible + span {
    outline: 2px solid var(--focus);
    outline-offset: -4px;
  }
  .segmented input:checked:focus-visible + span {
    outline-color: var(--on-primary);
  }
  .output-label {
    color: var(--muted);
  }
  .output {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .primary {
    min-width: 120px;
  }
</style>
