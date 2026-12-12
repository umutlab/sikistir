<script lang="ts">
  import FileImage from '@lucide/svelte/icons/file-image'
  import FileVideo from '@lucide/svelte/icons/file-video'
  import FileWarning from '@lucide/svelte/icons/file-warning'
  import FolderOpen from '@lucide/svelte/icons/folder-open'
  import X from '@lucide/svelte/icons/x'
  import { formatBytes, savedPercent, type Locale } from '../format'
  import { errorKey, t } from '../i18n'
  import { isActive, type Job } from '../jobs'

  type Props = {
    job: Job
    locale: Locale
    oncancel: (job: Job) => void
    onremove: (job: Job) => void
    onretry: (job: Job) => void
    onreveal: (path: string) => void
  }
  let { job, locale, oncancel, onremove, onretry, onreveal }: Props = $props()

  const percent = $derived(Math.round(job.percent))
  const share = (value: number) => new Intl.NumberFormat(locale, { style: 'percent' }).format(value / 100)
</script>

<li>
  <span class="kind" class:bad={job.status === 'failed'}>
    {#if job.kind === 'video'}<FileVideo size={20} aria-hidden="true" />
    {:else if job.kind === 'image'}<FileImage size={20} aria-hidden="true" />
    {:else}<FileWarning size={20} aria-hidden="true" />{/if}
  </span>

  <div class="body">
    <p class="name" title={job.path}>{job.name}</p>

    {#if job.status === 'failed'}
      <p class="bad" role="alert">{t(errorKey(job.errorCode ?? ''), locale)}</p>
      {#if job.log}
        <details>
          <summary>{t('button.details', locale)}</summary>
          <pre>{job.log}</pre>
        </details>
      {/if}
    {:else if job.status === 'running'}
      <div class="progress">
        <div
          class="bar"
          role="progressbar"
          aria-label="{t('progress.label', locale)}: {job.name}"
          aria-valuemin="0"
          aria-valuemax="100"
          aria-valuenow={percent}
        >
          <div class="fill" style:transform="scaleX({percent / 100})"></div>
        </div>
        <span>{share(percent)}</span>
      </div>
    {:else}
      <p class="status" aria-live="polite">
        {#if job.status === 'done' && job.result}
          {@const saved = savedPercent(job.result.before, job.result.after)}
          <strong>
            {formatBytes(job.result.before, locale)} → {formatBytes(job.result.after, locale)}
            {#if saved > 0}({share(saved)}){/if}
          </strong>
        {:else if job.status !== 'done'}
          {t(`status.${job.status}`, locale)} · {formatBytes(job.bytes, locale)}
        {/if}
      </p>
    {/if}
  </div>

  {#if job.status === 'failed' && job.kind}
    <button class="secondary" onclick={() => onretry(job)}>{t('button.retry', locale)}</button>
  {/if}
  {#if job.status === 'done' && job.result}
    <button
      class="ghost"
      aria-label="{t('button.reveal', locale)}: {job.name}"
      title={t('button.reveal', locale)}
      onclick={() => onreveal(job.result!.path)}
    >
      <FolderOpen size={18} aria-hidden="true" />
    </button>
  {/if}
  {#if isActive(job)}
    <button
      class="ghost"
      aria-label="{t('button.cancel', locale)}: {job.name}"
      title={t('button.cancel', locale)}
      onclick={() => oncancel(job)}
    >
      <X size={18} aria-hidden="true" />
    </button>
  {:else}
    <button
      class="ghost"
      aria-label="{t('button.remove', locale)}: {job.name}"
      title={t('button.remove', locale)}
      onclick={() => onremove(job)}
    >
      <X size={18} aria-hidden="true" />
    </button>
  {/if}
</li>

<style>
  li {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 12px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 10px;
  }
  .kind {
    color: var(--primary);
    display: flex;
  }
  .body {
    flex: 1;
    min-width: 0;
  }
  p {
    margin: 0;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .status {
    color: var(--muted);
    font-size: 0.875rem;
  }
  .status strong {
    color: var(--text);
  }
  .bad {
    color: var(--danger);
    font-size: 0.875rem;
  }
  .progress {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.875rem;
    font-variant-numeric: tabular-nums;
  }
  .bar {
    flex: 1;
    height: 8px;
    overflow: hidden;
    background: var(--tint);
    border-radius: 4px;
  }
  .fill {
    height: 100%;
    background: var(--primary);
    transform-origin: left;
    transition: transform 200ms;
  }
  details {
    font-size: 0.8125rem;
  }
  summary {
    cursor: pointer;
  }
  pre {
    max-height: 120px;
    overflow: auto;
    white-space: pre-wrap;
  }
</style>
