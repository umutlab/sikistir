<script lang="ts">
  import Upload from '@lucide/svelte/icons/upload'
  import type { Locale } from '../format'
  import { t } from '../i18n'

  let { locale, over, compact, onpick }: { locale: Locale; over: boolean; compact: boolean; onpick: () => void } =
    $props()
</script>

<div class="zone" class:over class:compact>
  <Upload size={compact ? 20 : 36} aria-hidden="true" />
  <div>
    <p class="title">{t('drop.title', locale)}</p>
    {#if !compact}<p class="hint">{t('drop.or', locale)}</p>{/if}
  </div>
  <button data-pick class="secondary" onclick={onpick}>{t('drop.button', locale)}</button>
</div>

<style>
  .zone {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    flex: 1;
    padding: 24px;
    border: 2px dashed var(--border-strong);
    border-radius: 12px;
    color: var(--primary);
    text-align: center;
    transition: background-color 150ms, border-color 150ms;
  }
  .compact {
    flex: 0 0 auto;
    flex-direction: row;
    padding: 10px 16px;
  }
  .over {
    border-color: var(--primary);
    background: var(--tint);
  }
  p {
    margin: 0;
  }
  .title {
    font-weight: 600;
    color: var(--text);
  }
  .hint {
    color: var(--muted);
    font-size: 0.875rem;
  }
</style>
