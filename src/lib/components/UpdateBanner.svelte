<script lang="ts">
  import Download from '@lucide/svelte/icons/download'
  import type { Locale } from '../format'
  import { t } from '../i18n'
  import type { Update } from '../update'

  type Props = { update: Update; locale: Locale; ondownload: () => void; ondismiss: () => void }
  let { update, locale, ondownload, ondismiss }: Props = $props()
</script>

<section role="status" aria-labelledby="update-title">
  <div class="text">
  <h2 id="update-title">{t('update.title', locale)}: {update.version}</h2>
  {#if update.notes}
    <!-- Focusable so that long notes can be scrolled from the keyboard. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div class="notes" tabindex="0">{update.notes}</div>
  {/if}
  </div>
  <div class="actions">
    <button class="secondary" onclick={ondismiss}>{t('update.later', locale)}</button>
    <button class="primary" onclick={ondownload}>
      <Download size={16} aria-hidden="true" />
      {t('update.download', locale)}
    </button>
  </div>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 12px 16px 0;
    padding: 10px 12px;
    border: 1px solid var(--border-strong);
    border-radius: 10px;
    background: var(--tint);
  }
  h2 {
    margin: 0;
    font-size: 0.9375rem;
  }
  .notes {
    max-height: 6rem;
    overflow-y: auto;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font-size: 0.8125rem;
    user-select: text;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  .text {
    min-width: 0;
  }
  /* Short windows: keep the banner low so the file list stays on screen. */
  @media (max-height: 600px) {
    section {
      flex-direction: row;
      align-items: center;
      justify-content: space-between;
      padding: 6px 12px;
    }
    .notes {
      max-height: 2.5rem;
    }
    .actions {
      flex-shrink: 0;
    }
  }
</style>
